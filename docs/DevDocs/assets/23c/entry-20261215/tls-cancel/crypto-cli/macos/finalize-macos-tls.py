"""Collect bounded macOS TLS CI evidence and reject oversize files or private key material."""
import argparse,datetime,hashlib,json,os,pathlib,platform,shutil,subprocess,sys
P=pathlib.Path
MAX_BYTES=1024*1024
PRIVATE_MARKERS=[b'PRIVATE KEY-----']
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def write(p,j):P(p).write_text(json.dumps(j,indent=2)+'\n',encoding='utf-8')
def find_repo():
 here=P(__file__).resolve().parent
 for candidate in [here,*here.parents]:
  if (candidate/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json').is_file():return candidate
 raise SystemExit('cannot locate repository root')
def version(argv):
 try:
  r=subprocess.run(argv,capture_output=True,text=True,timeout=20)
  return (r.stdout or r.stderr).strip() or None
 except (OSError,subprocess.SubprocessError):return None
def key_like(path,data):
 return any(token in path.name for token in ['server-key','untrusted-key']) or path.suffix=='.pk8' or any(marker in data for marker in PRIVATE_MARKERS)
def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--receipt',required=True)
 p.add_argument('--repo')
 p.add_argument('--prepare-receipt')
 p.add_argument('--fixture-output')
 p.add_argument('--core')
 p.add_argument('--probe-outcome');p.add_argument('--verify-outcome');p.add_argument('--fixture-outcome');p.add_argument('--prepare-outcome');p.add_argument('--build-outcome')
 p.add_argument('--artifact-name',help='Optional explicit artifact name recorded in ci.json; defaults to ollvm-macos-tls-<run_id>-<attempt>')
 a=p.parse_args();receipt=P(a.receipt).resolve();repo=P(a.repo).resolve() if a.repo else find_repo();receipt.mkdir(parents=True,exist_ok=True)
 setup=receipt/'setup';setup.mkdir(parents=True,exist_ok=True)
 quarantine=receipt.parent/(receipt.name+'-quarantine');omitted=[];problems=[]
 def exclude(rel,reason,path):
  omitted.append(dict(path=rel,reason=reason,bytes=path.stat().st_size if path.exists() else None,sha256=sha(path) if path.is_file() else None))
 def copy_bounded(src,dst,name):
  rel=dst.relative_to(receipt).as_posix()
  if not src.is_file():return
  size=src.stat().st_size
  if size>MAX_BYTES:
   exclude(rel,'source-exceeds-1MiB',src);return
  data=src.read_bytes()
  if key_like(src,data):
   exclude(rel,'private-key-material',src);problems.append('private key material in setup source: '+str(src));return
  dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(src,dst)
 if a.prepare_receipt and P(a.prepare_receipt).is_dir():
  prepare=P(a.prepare_receipt).resolve()
  for src in sorted(x for x in prepare.rglob('*') if x.is_file()):
   copy_bounded(src,setup/src.relative_to(prepare),src)
 if a.fixture_output and P(a.fixture_output).is_dir():
  fixture=P(a.fixture_output).resolve()
  for src in sorted(x for x in fixture.rglob('*') if x.is_file()):
   dst=setup/('fixture-archives.json' if src.name=='archives.json' else src.relative_to(fixture))
   copy_bounded(src,dst,src)
 # File-level boundedness and key scan over the assembled receipt.
 for path in sorted(x for x in receipt.rglob('*') if x.is_file()):
  rel=path.relative_to(receipt).as_posix();size=path.stat().st_size
  if rel=='index.json':continue
  data=path.read_bytes() if size<=2*MAX_BYTES else b''
  reason=None
  if size>MAX_BYTES:reason='exceeds-1MiB'
  elif key_like(path,data):reason='private-key-material'
  if reason:
   target=quarantine/rel;target.parent.mkdir(parents=True,exist_ok=True);shutil.move(str(path),str(target))
   omitted.append(dict(path=rel,reason=reason,bytes=size,sha256=hashlib.sha256(data if data else b'').hexdigest() if data else None))
   if reason=='private-key-material' or not rel.startswith('setup/'):problems.append(rel+': '+reason)
 manifest_path=setup/'compiled-macos-manifest.json';fixture_archives_path=setup/'fixture-archives.json'
 fixture_meta=None
 if fixture_archives_path.is_file():
  try:
   fa=json.loads(fixture_archives_path.read_text(encoding='utf-8'));fixture_meta=dict(target=fa.get('target'),features=fa.get('features'),core_features=fa.get('core_features'),core=fa.get('core'),http=fa.get('http'))
  except (OSError,json.JSONDecodeError) as error:fixture_meta=dict(error=repr(error))
 probe_summary=None;probe_dir=receipt/'probe'
 if (probe_dir/'summary.json').is_file():
  try:
   summary=json.loads((probe_dir/'summary.json').read_text(encoding='utf-8'));probe_summary=dict(complete=summary.get('complete'),execution_complete=summary.get('execution_complete'),capabilities_complete=summary.get('capabilities_complete'),blocked_variants=summary.get('blocked_variants'),builds=len(summary.get('builds',[])),records=len(summary.get('records',[])),capability_calls=len(summary.get('capabilities',[])),materials=summary.get('materials'),platform=summary.get('platform'))
  except (OSError,json.JSONDecodeError) as error:probe_summary=dict(error=repr(error))
 template_head_sha=None
 try:
  shown=subprocess.run(['git','-C',str(repo),'show','HEAD:core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json'],capture_output=True,timeout=30)
  if shown.returncode==0:template_head_sha=hashlib.sha256(shown.stdout).hexdigest()
 except (OSError,subprocess.SubprocessError):pass
 core_identity=None
 if a.core and P(a.core).is_file():
  core=P(a.core).resolve();core_identity=dict(path=str(core),bytes=core.stat().st_size,sha256=sha(core))
 default_artifact=('ollvm-macos-tls-'+str(os.environ.get('GITHUB_RUN_ID'))+'-'+str(os.environ.get('GITHUB_RUN_ATTEMPT'))) if os.environ.get('GITHUB_RUN_ID') else None
 ci=dict(schema_version=1,created_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),workflow=os.environ.get('GITHUB_WORKFLOW'),repository=os.environ.get('GITHUB_REPOSITORY'),run_id=os.environ.get('GITHUB_RUN_ID'),run_attempt=os.environ.get('GITHUB_RUN_ATTEMPT'),job=os.environ.get('GITHUB_JOB'),sha=os.environ.get('GITHUB_SHA'),ref=os.environ.get('GITHUB_REF'),event=os.environ.get('GITHUB_EVENT_NAME'),runner=dict(os=os.environ.get('RUNNER_OS'),arch=os.environ.get('RUNNER_ARCH'),image_os=os.environ.get('ImageOS'),image_version=os.environ.get('ImageVersion')),outcomes=dict(prepare=a.prepare_outcome,build=a.build_outcome,fixture=a.fixture_outcome,probe=a.probe_outcome,verify=a.verify_outcome),tools=dict(rustc=version(['rustc','--version']),cargo=version(['cargo','--version']),bun=version(['bun','--version']),python=version(['python3','--version']),python_ssl=version(['python3','-c','import ssl;print(ssl.OPENSSL_VERSION)']),openssl=version(['openssl','version']),uname=version(['uname','-a']),sw_vers=version(['sw_vers'])),materials=dict(core=core_identity,compiled_manifest=dict(path=str(manifest_path),bytes=manifest_path.stat().st_size,sha256=sha(manifest_path)) if manifest_path.is_file() else None,fixture_archives=fixture_meta,committed_template_head_sha256=template_head_sha),probe=probe_summary,artifact=dict(name=a.artifact_name or default_artifact,max_single_file_bytes=MAX_BYTES,private_key_files='forbidden'),omitted=omitted,problems=problems)
 write(receipt/'ci.json',ci)
 if omitted:write(receipt/'omitted.json',dict(omitted=omitted))
 files=[]
 for path in sorted(x for x in receipt.rglob('*') if x.is_file() and x.relative_to(receipt).as_posix()!='index.json'):
  files.append(dict(path=path.relative_to(receipt).as_posix(),bytes=path.stat().st_size,sha256=sha(path)))
 write(receipt/'index.json',dict(schema_version=1,files=files))
 print('finalize-macos-tls:',len(files),'files; omitted',len(omitted),'problems',len(problems))
 if problems:
  for item in problems:print('PROBLEM:',item,file=sys.stderr)
  raise SystemExit(1)
if __name__=='__main__':main()
