"""Actual CLI publication probes; no power-loss or exact-phase kill claim."""
import argparse,ctypes,hashlib,json,os,pathlib,shutil,subprocess
P=pathlib.Path
def main():
 p=argparse.ArgumentParser()
 for k in ['repo','core','runtime','manifest','work','summary']:p.add_argument('--'+k,required=True)
 a=p.parse_args();work=P(a.work);m=json.loads(P(a.manifest).read_text());source=work/'control.xiao';out=work/'transactions.exe';env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1')
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
 cli=[shutil.which('bun'),str(P(a.repo)/'cli/ts/src/main.ts')];rows=[];receipt=P(a.summary).parent
 def cmd(output):return cli+['build',str(source),'-o',str(output),'-O0','--json','-fla','--obf-seed','1']
 def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None
 def cache():
  root=work/'.xiao-cache/xiao.obfuscation.v1';return sorted(f.name for f in root.iterdir()) if root.exists() else []
 def call(label,output=out,fail=False):
  old=sha(output);before=cache();r=subprocess.run(cmd(output),env=env,cwd=work,capture_output=True,timeout=360);j=json.loads(r.stdout);(receipt/(label+'.stdout.log')).write_bytes(r.stdout);(receipt/(label+'.stderr.log')).write_bytes(r.stderr);row=dict(case=label,exit=r.returncode,response=j,old_sha256=old,new_sha256=sha(output),cache_before=before,cache_after=cache());rows.append(row)
  if fail:
   assert r.returncode and old==sha(output) and before==cache() and not output.with_suffix('.ll').exists();row.update(status='rejected',old_preserved=True,no_new_ir=True,no_success_cache=True)
  else:
   assert r.returncode==0,j;run=subprocess.run([str(output)],capture_output=True,timeout=30);assert (run.stdout,run.stderr,run.returncode)==(b'0\n0\n1\n1\n',b'',0);row.update(status='success',runtime_exit=run.returncode,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex())
  P(a.summary).write_text(json.dumps(dict(records=rows,complete=False,release_authorized=False),indent=2)+'\n')
 call('transaction-baseline')
 if os.name=='nt':
  k=ctypes.WinDLL('kernel32',use_last_error=True);k.CreateFileW.argtypes=[ctypes.c_wchar_p,ctypes.c_uint32,ctypes.c_uint32,ctypes.c_void_p,ctypes.c_uint32,ctypes.c_uint32,ctypes.c_void_p];k.CreateFileW.restype=ctypes.c_void_p;k.CloseHandle.argtypes=[ctypes.c_void_p];h=k.CreateFileW(str(out),0x80000000,1,None,3,0,None);assert h not in [None,ctypes.c_void_p(-1).value]
  try:call('transaction-locked',fail=True)
  finally:k.CloseHandle(h)
  call('transaction-unlocked-recovery')
 blocked=work/'output-directory';blocked.mkdir(exist_ok=True);call('transaction-directory',blocked,True)
 stale=work/'.xiao-obf-r4-stale';stale.mkdir(exist_ok=True);(stale/'partial').write_bytes(b'old interrupted staging');call('transaction-stale-recovery');assert (stale/'partial').read_bytes()==b'old interrupted staging'
 procs=[subprocess.Popen(cmd(out),cwd=work,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE) for _ in range(2)];results=[]
 for i,proc in enumerate(procs):
  stdout,stderr=proc.communicate(timeout=360);(receipt/f'concurrent-{i}.stdout.log').write_bytes(stdout);(receipt/f'concurrent-{i}.stderr.log').write_bytes(stderr);results.append(dict(exit=proc.returncode,response=json.loads(stdout)))
 assert all(r['exit']==0 for r in results),results
 run=subprocess.run([str(out)],capture_output=True,timeout=30);assert (run.stdout,run.stderr,run.returncode)==(b'0\n0\n1\n1\n',b'',0)
 rows.append(dict(case='same-output-two-cli',status='success',results=results,exe_sha256=sha(out),stdout_hex=run.stdout.hex(),runtime_exit=0,cached_case_only=True))
 rows += [dict(case=c,status='not_run',reason=r) for c,r in [('precise-publish-kill','No exact phase trigger; random delay not evidence'),('power-loss','No isolated VM experiment'),('unwritable-parent','No unprivileged ACL fixture; directory/lock separate'),('stale-deletion','Stale staging preserved; not garbage collection')]]
 P(a.summary).write_text(json.dumps(dict(scope='actual-xiao-build-cli',core_sha256=sha(P(a.core)),records=rows,complete=True,release_authorized=False),indent=2)+'\n')
if __name__=='__main__':main()
