"""Bounded isolated real plugin builds; fixed source bytes verified before/after."""
import hashlib,json,os,pathlib,shutil,subprocess,time
P=pathlib.Path;repo=P(__file__).resolve().parents[6];rec=P(__file__).parent;rec.mkdir(exist_ok=True);work=P('D:/Temp/23c1e-windows');work.mkdir(exist_ok=True);source=work/'source';original=P('D:/Temp/xiao-23b-observer-source2');files=json.loads((repo/'docs/DevDocs/assets/23b/entry-20261213/source-files.json').read_text(encoding='utf-8'))
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
assert not source.exists()
for e in files:
 assert sha(original/e['path'])==e['sha256'],e['path']
 path=source/e['path'];path.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(original/e['path'],path)
(rec/'source-verification.json').write_text(json.dumps(dict(files=len(files),all_expected_sha256_match=True,original=str(original),isolated=str(source),source_identity=json.loads((repo/'docs/DevDocs/assets/23b/entry-20261213/source-identity.json').read_text())),indent=2)+'\n')
env=os.environ.copy();sdk=P('D:/Program Dev/msys64/ucrt64');env['PATH']=str(sdk/'bin')+os.pathsep+env['PATH'];rows=[]
def run(label,argv,timeout=900):
 start=time.monotonic();row=dict(label=label,argv=argv,timeout_seconds=timeout,status='running');rows.append(row);save()
 with (rec/(label+'.stdout.log')).open('wb') as stdout,(rec/(label+'.stderr.log')).open('wb') as stderr:
  proc=subprocess.Popen(argv,env=env,stdout=stdout,stderr=stderr)
  try:code=proc.wait(timeout=timeout)
  except subprocess.TimeoutExpired:
   subprocess.run(['taskkill','/PID',str(proc.pid),'/T','/F'],capture_output=True);code=proc.wait();row['timed_out']=True
 row.update(exit=code,seconds=time.monotonic()-start,status='success' if code==0 else 'failed');save();print(label,row['status'],round(row['seconds'],2),flush=True);return code
def save(): (rec/'windows-build.json').write_text(json.dumps(dict(records=rows,complete=False,release_authorized=False),indent=2)+'\n')
for name,flag in [('rtti-off','-fno-rtti'),('eh-off','-fno-exceptions')]:
 build=work/name
 cmd=['cmake','-S',str(source),'-B',str(build),'-G','Ninja','-DLLVM_DIR='+str(sdk/'lib/cmake/llvm'),'-DCMAKE_C_COMPILER='+str(sdk/'bin/gcc.exe'),'-DCMAKE_CXX_COMPILER='+str(sdk/'bin/g++.exe'),'-D_AES_CLANG_EXE='+str(sdk/'bin/clang.exe'),'-DOBF_ENABLE_RDTSC_STRETCH=OFF','-DCMAKE_BUILD_TYPE=Release','-DCMAKE_CXX_FLAGS='+flag]
 if run(name+'-configure',cmd,120):continue
 for f in ['CMakeCache.txt','build.ninja','CMakeFiles/rules.ninja']:shutil.copyfile(build/f,rec/(name+'-'+P(f).name))
 # EH-off compiles its real exception-using TU first: do not spend a full build to learn the compiler rejects it.
 target=['--target','CMakeFiles/Obfuscator.dir/ObfuscationConfig.cpp.obj'] if name=='eh-off' else []
 code=run(name+'-build',['cmake','--build',str(build),*target,'-j','2'],900 if name=='rtti-off' else 180)
 plugin=build/'Obfuscator.dll'
 if code==0 and plugin.exists():shutil.copyfile(plugin,work/(name+'.dll'));rows[-1].update(plugin=str(work/(name+'.dll')),plugin_sha256=sha(plugin));save()
for e in files:assert sha(original/e['path'])==e['sha256'] and sha(source/e['path'])==e['sha256']
(rec/'windows-build.json').write_text(json.dumps(dict(records=rows,complete=True,original_source_unchanged=True,release_authorized=False),indent=2)+'\n')

