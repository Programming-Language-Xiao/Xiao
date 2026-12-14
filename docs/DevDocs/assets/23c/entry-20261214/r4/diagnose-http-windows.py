"""Observe actual fixed linker argv; replay copied object for diagnostic logs only."""
import hashlib,json,os,pathlib,shutil,subprocess,sys,time
sys.path.insert(0,'D:/Temp/23c-evidence-tools')
import psutil
P=pathlib.Path
repo=P(__file__).resolve().parents[6]; rec=P(__file__).parent/'windows-http-1b'; work=P('D:/Temp/23c1b-http')
mf=repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json'; m=json.loads(mf.read_text())
env=os.environ.copy();env.update(XIAO_CORE_PATH='D:/Temp/23c1b-paired/baseline-core.exe',XIAO_RUNTIME_LIBRARY=str(work/'base/xiao_runtime.lib'),XIAO_HOME=str(work/'home'),NO_COLOR='1')
for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
out=work/'diagnose.exe'; old=b'previous HTTP EXE';out.write_bytes(old)
cmd=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts'),'build',str(work/'http.xiao'),'-o',str(out),'-O0','--json','-fla','--obf-seed','1']
cache=work/'.xiao-cache/xiao.obfuscation.v1';before=sorted(p.name for p in cache.iterdir()) if cache.exists() else []
captured=[]; seen=set()
with (rec/'diagnose.stdout.log').open('wb') as stdout,(rec/'diagnose.stderr.log').open('wb') as stderr:
 p=subprocess.Popen(cmd,cwd=work,env=env,stdout=stdout,stderr=stderr)
 while p.poll() is None:
  for child in psutil.process_iter(['pid','name','cmdline']):
   try:
    if child.pid in seen or child.info['name'].lower()!='lld-link.exe':continue
    argv=child.info['cmdline']; seen.add(child.pid);copies={}
    for arg in argv[1:]:
     path=P(arg)
     if path.suffix in ['.o','.obj'] and path.is_file():
      dest=work/('captured-'+path.name);shutil.copyfile(path,dest);copies[arg]=str(dest)
    captured.append(dict(argv=argv,object_copies=copies))
   except (psutil.Error,OSError):pass
  time.sleep(.005)
 exitcode=p.returncode
rows=[]
for capture in captured:
 if not any('xiao-obfuscated' in name for name in capture['object_copies']):continue
 for label,extra in [('replay',[]),('replay-iphlpapi',[str(P(m['link_directories'][2])/'iphlpapi.lib')])]:
  argv=[capture['object_copies'].get(arg,arg) for arg in capture['argv']]
  argv=[('/out:'+str(work/(label+'.exe'))) if arg.lower().startswith(('/out:','-out:')) else ('/MAP:'+str(work/(label+'.map'))) if arg.lower().startswith('/map:') else arg for arg in argv]+extra
  clean={'SystemRoot':'C:/Windows','WINDIR':'C:/Windows','PATH':'C:/Windows/System32','TEMP':os.environ['TEMP'],'TMP':os.environ['TEMP']}
  r=subprocess.run(argv,env=clean,cwd=P(argv[0]).parent,capture_output=True,timeout=90)
  (rec/(label+'.stdout.log')).write_bytes(r.stdout);(rec/(label+'.stderr.log')).write_bytes(r.stderr)
  rows.append(dict(case=label,argv=argv,exit=r.returncode,scope='independent replay; never CLI success'))
sha=lambda p:hashlib.sha256(P(p).read_bytes()).hexdigest()
receipt=dict(argv=cmd,exit=exitcode,captured=captured,replays=rows,core_sha256=sha(env['XIAO_CORE_PATH']),manifest_sha256=sha(mf),http_sha256=sha(work/'base/http/xiao_runtime_http.lib'),release_http_sha256=sha(repo/'core/rust/target/release/xiao_runtime_http.lib'),old_preserved=out.read_bytes()==old,no_new_ir=not out.with_suffix('.ll').exists(),no_success_cache=before==(sorted(p.name for p in cache.iterdir()) if cache.exists() else []))
(rec/'diagnosis.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(dict(exit=exitcode,captured=len(captured),replays=[r['exit'] for r in rows])))
