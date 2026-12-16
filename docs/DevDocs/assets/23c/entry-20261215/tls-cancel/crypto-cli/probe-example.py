"""Run the corrected Windows obfuscation example commands and verify output naming."""
import argparse,hashlib,json,os,pathlib,shutil,subprocess,sys
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def write(p,j):P(p).write_text(json.dumps(j,indent=2)+'\n',encoding='utf-8')
def main():
 p=argparse.ArgumentParser()
 for key in ['repo','core','runtime','manifest','work','receipt']:p.add_argument('--'+key,required=True)
 a=p.parse_args();repo=P(a.repo).resolve();work=P(a.work).resolve();rec=P(a.receipt).resolve()
 work.mkdir(parents=True,exist_ok=True);rec.mkdir(parents=True,exist_ok=True)
 assert not (rec/'summary.json').exists(),'use a new receipt directory'
 assert not any((d/'config.xiao').exists() for d in [work,*work.parents]),'config-free work ancestry required'
 assert not (work/'.xiao-cache/xiao.obfuscation.v1').exists(),'fresh isolated cache required'
 m=json.loads(P(a.manifest).read_text())
 env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1',CARGO_BUILD_JOBS='2')
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
 cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
 original=(repo/'docs/UseDocs/tooling/cli/obfuscation-example.xiao').read_bytes();assert original==b'for value in [1]\n    print(value)\n'
 src=work/'obfuscation-example.xiao';src.write_bytes(original);(rec/'obfuscation-example.xiao').write_bytes(original)
 rows=[]
 def save(done=False):write(rec/'summary.json',dict(scope='Windows corrected obfuscation-example commands and output naming',complete=done,builds=rows,materials=dict(core_sha256=sha(a.core),runtime_sha256=sha(a.runtime),manifest_sha256=sha(a.manifest),source_sha256=sha(src)),platform=sys.platform,release_authorized=False))
 save()
 cases=[('doc-plain',['-o','plain.exe','-O0'],'plain.exe',None),('doc-obfuscated',['-o','obfuscated.exe','-O0','-fla','-bcf','-sub','--obf-seed','1'],'obfuscated.exe',None),('explicit-noext',['-o','plain-noext','-O0'],'plain-noext',work/'plain-noext.exe'),('default-omitted',['-O0'],'build/obfuscation-example.exe',work/'build/obfuscation-example')]
 for name,extra,out_rel,absent in cases:
  argv=cli+['build','obfuscation-example.xiao',*extra]
  result=subprocess.run(argv,cwd=work,env=env,capture_output=True,timeout=380)
  (rec/(name+'.build.stdout.log')).write_bytes(result.stdout);(rec/(name+'.build.stderr.log')).write_bytes(result.stderr)
  out=work/out_rel;row=dict(case=name,argv=argv,exit=result.returncode,build_stdout_hex=result.stdout.hex(),build_stderr_hex=result.stderr.hex(),output=out_rel,output_exists=out.is_file(),absent_path=str(absent) if absent else None,absent_path_exists=absent.exists() if absent else None);rows.append(row);save()
  if result.returncode:row.update(status='failed',error='build exited nonzero');save();raise AssertionError(row)
  assert out.is_file(),row
  if absent:assert not absent.exists(),row
  row['output_bytes']=out.stat().st_size;row['output_sha256']=sha(out)
  run=subprocess.run([str(out)],cwd=work,env=env,capture_output=True,timeout=30)
  (rec/(name+'.run.stdout.log')).write_bytes(run.stdout);(rec/(name+'.run.stderr.log')).write_bytes(run.stderr)
  row.update(run_argv=[str(out)],run_exit=run.returncode,run_stdout_hex=run.stdout.hex(),run_stderr_hex=run.stderr.hex())
  if run.returncode!=0 or run.stdout!=b'1\n' or run.stderr!=b'':row.update(status='failed',error='run output/exit mismatch');save();raise AssertionError(row)
  row['status']='success';save()
 save(True)
if __name__=='__main__':main()
