"""23C-1B isolated paired-driver candidates. Actual CLI only."""
import argparse,copy,hashlib,json,os,pathlib,shutil,subprocess,time
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser()
 for k in ['repo','snapshot','target','work','receipt','core','runtime','manifest','sdk']:p.add_argument('--'+k,required=True)
 p.add_argument('--cases',default='clang,linker,crt')
 p.add_argument('--resume',action='store_true')
 p.add_argument('--no-baseline',action='store_true')
 p.add_argument('--plugin',default='')
 a=p.parse_args();repo=P(a.repo).resolve();snap=P(a.snapshot);work=P(a.work);rec=P(a.receipt);work.mkdir(parents=True,exist_ok=True);rec.mkdir(parents=True,exist_ok=True)
 ext='.exe' if os.name=='nt' else '';base=json.loads(P(a.manifest).read_text());baseline=work/('baseline-core'+ext)
 if not baseline.exists():shutil.copyfile(a.core,baseline);baseline.chmod(0o755)
 rows=[];probe=repo/'docs/DevDocs/assets/23c/entry-20261214/r4/probe-material-cli.py';cliwork=work/'cli';cliwork.mkdir(exist_ok=True);sdk=P(a.sdk)
 def run(label,cmd,env=None):
  t=time.monotonic();r=subprocess.run(cmd,env=env,capture_output=True,timeout=1200);(rec/(label+'.stdout.log')).write_bytes(r.stdout);(rec/(label+'.stderr.log')).write_bytes(r.stderr)
  assert r.returncode==0,(label,r.returncode,r.stderr[-2400:])
  return r,time.monotonic()-t
 def cli(label,core,mf,fault=False,hit='miss'):
  cmd=[__import__('sys').executable,str(probe),'--core',str(core),'--runtime',a.runtime,'--sdk',a.sdk,'--manifest',str(mf),'--work',str(cliwork),'--summary',str(rec/(label+'.json')),'--label',label,'--cache-expect',hit]
  if fault:cmd+=['--fault']
  return run(label+'-cli',cmd)
 if not a.no_baseline:cli('baseline',baseline,P(a.manifest),hit='hit' if a.resume else 'miss')
 for case in a.cases.split(','):
  row=dict(case=case,status='failed');rows.append(row)
  try:
   m=copy.deepcopy(base)
   if case in ['clang','linker']:
    folder=work/(case+'-sdk')/'bin';folder.mkdir(parents=True,exist_ok=True)
    original_clang=P(next(f['path'] for f in m['files'] if f['role']=='clang'));original_link=P(next(f['path'] for f in m['files'] if f['role']=='linker'))
    # Paired installed directory: MSVC clang ignores --ld-path.
    for src in original_clang.parent.iterdir():
     if src.is_file() and (src.name in [original_clang.name,original_link.name] or src.suffix.lower()=='.dll'):
      shutil.copy2(src,folder/src.name)
    # Linux clang uses ld.lld when explicitly selected; preserve the sibling as well.
    for name in ['ld.lld','lld','lld-link']:
     src=original_link.parent/name
     if src.is_file() and not (folder/name).exists():shutil.copy2(src,folder/name)
    candidate=folder/(original_clang.name if case=='clang' else original_link.name)
    row['base_material_sha256']=sha(original_clang if case=='clang' else original_link)
    with candidate.open('ab') as f:f.write(b'XIAO-23C1B-NONLOADED-OVERLAY\n')
    for f in m['files']:
     if f['role'] in ['clang','linker']:
      path=folder/P(f['path']).name;f.update(path=str(path),sha256=sha(path))
    clang=folder/original_clang.name;link=folder/original_link.name
    for executable in [clang,link]:
     if os.name!='nt':executable.chmod(0o755)
    row['executable_modes']={str(p):oct(p.stat().st_mode & 0o777) for p in [clang,link]}
    version,_=run(case+'-version',[str(clang),'--version']);row['installed_dir_output']=version.stdout.decode(errors='replace')
    obj=work/'plan.o';src=work/'plan.c';src.write_text('int main(void){return 0;}\n')
    run(case+'-object',[str(clang),'-c',str(src),'-o',str(obj)])
    plan,_=run(case+'-plan',[str(clang),str(obj),'-nostdlib','-fuse-ld=lld','-###','-o',str(work/'plan.out')])
    lines=[line for line in plan.stderr.decode(errors='replace').splitlines() if line.lstrip().startswith('"')]
    row.update(plan_lines=lines,manifest_linker=str(link))
    assert len(lines)==1
    first=__import__('re').match(r'\s*"((?:\\.|[^"])*)"',lines[0]).group(1)
    first=first.replace('\\\\','\\').replace('\\\"','"')
    selected=P(first)
    if os.name=='nt' and not selected.suffix:selected=selected.with_suffix('.exe')
    assert selected.resolve()==link.resolve(),(selected,link)
    row['plan_linker_canonical_match']=True
   elif case=='http-plan':
    candidate=next(root/'iphlpapi.lib' for root in map(P,m['link_directories']) if (root/'iphlpapi.lib').is_file())
    m['link_inputs'].append(str(candidate))
    row['explicit_http_system_library']=str(candidate)
   elif case in ['rtti-off','eh-off']:
    candidate=P(a.plugin);assert candidate.is_file()
    for f in m['files']:
     if f['role']=='plugin':f.update(path=str(candidate),sha256=sha(candidate))
    row['configuration_mismatch_only']=True
   elif case=='crt':
    # Empty the explicitly selected required CRT archive on Windows.
    if os.name=='nt':
     original=next(P(x) for x in m['link_inputs'] if P(x).name.lower()=='ucrt.lib')
     candidate=work/'empty-ucrt.lib';candidate.write_bytes(b'!<arch>\n')
     m['link_inputs']=[str(candidate) if P(x)==original else x for x in m['link_inputs']]
    else:
     # Replace actual required libc via a cloned search root first in -L order.
     root=work/'crt-root';root.mkdir(exist_ok=True);original=P('/usr/lib/x86_64-linux-gnu/libc.so')
     candidate=root/'libc.so';candidate.write_bytes(b'!<arch>\n')
     m['link_directories'].insert(0,str(root))
    for f in m['files']:
     if P(f['path'])==original:f.update(path=str(candidate),sha256=sha(candidate))
    row.update(base_material_sha256=sha(original),original_input=str(original))
   else:raise ValueError(case)
   row['variant_material_sha256']=sha(candidate)
   mf=snap/'core/rust/crates/xiao-codegen-llvm/src/obfuscation'/P(a.manifest).name;mf.write_text(json.dumps(m,indent=2)+'\n')
   frozen=rec/(case+'.manifest.json');shutil.copyfile(mf,frozen);row['manifest_sha256']=sha(frozen)
   env=os.environ.copy();env.update(CARGO_BUILD_JOBS='2',CARGO_PROFILE_DEV_OPT_LEVEL='1',CARGO_TARGET_DIR=a.target)
   _,seconds=run(case+'-build',['cargo','build','--locked','--manifest-path',str(snap/'core/rust/Cargo.toml'),'-p','xiao-driver','--bin','xiao-core'],env)
   core=work/(case+'-core'+ext);shutil.copyfile(P(a.target)/'debug'/('xiao-core'+ext),core);core.chmod(0o755);row.update(core_sha256=sha(core),core_build_seconds=seconds)
   cli(case,core,frozen,fault=case=='crt')
   evidence=json.loads((rec/(case+'.json')).read_text());last=evidence['records'][-1]
   row.update(status='rejected' if case=='crt' else 'success',code=last.get('code'),stage=last.get('stage'))
   if case!='crt':
    cli(case+'-restored',baseline,P(a.manifest),hit='hit');row['original_core_restored_hit']=True
    row['core_sha_confounds_material_only_causality']=True
  except Exception as error:row['error']=str(error)[-5000:]
  (rec/('matrix-'+a.cases.replace(',','-')+'.json')).write_text(json.dumps(dict(records=rows,complete=False,release_authorized=False),indent=2)+'\n')
 (rec/('matrix-'+a.cases.replace(',','-')+'.json')).write_text(json.dumps(dict(records=rows,complete=True,release_authorized=False),indent=2)+'\n')
if __name__=='__main__':main()
