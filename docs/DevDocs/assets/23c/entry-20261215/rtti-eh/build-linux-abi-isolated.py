"""Linux fixed-source alternate RTTI/stdlib ABI builds, bounded and isolated."""
import hashlib,json,os,pathlib,shutil,subprocess,time
P=pathlib.Path;repo=P(__file__).resolve().parents[6];rec=P(__file__).parent/'linux';rec.mkdir(exist_ok=True);work=P('/root/23c1e-linux');work.mkdir(exist_ok=True);source=work/'source';original=P('/mnt/d/Temp/xiao-23b-observer-source3');files=json.loads((repo/'docs/DevDocs/assets/23b/entry-20261213/source-files.json').read_text());sdk=P('/root/23fix-sdk/LLVM-23.1.7-Linux-X64');rows=[]
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
assert source.exists()
for entry in files:
 assert sha(original/entry['path'])==entry['sha256'],entry['path']
 dest=source/entry['path'];dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(original/entry['path'],dest)
(rec/'abi-isolated-source-verification.json').write_text(json.dumps(dict(files=len(files),all_expected_sha_match=True,original=str(original),isolated=str(source)),indent=2)+'\n')
env=os.environ.copy();env['PATH']=str(sdk/'bin')+os.pathsep+env['PATH']
def save(done=False):(rec/'abi-isolated-build-matrix.json').write_text(json.dumps(dict(records=rows,complete=done,release_authorized=False),indent=2)+'\n')
def run(label,argv,limit=900):
 row=dict(label=label,argv=argv,limit_seconds=limit,status='running');rows.append(row);save();start=time.monotonic()
 with (rec/(label+'.stdout.log')).open('wb') as stdout,(rec/(label+'.stderr.log')).open('wb') as stderr:
  proc=subprocess.Popen(argv,env=env,stdout=stdout,stderr=stderr,start_new_session=True)
  try:code=proc.wait(timeout=limit)
  except subprocess.TimeoutExpired:
   import signal
   os.killpg(proc.pid,signal.SIGKILL);code=proc.wait();row['timed_out']=True
 row.update(exit=code,seconds=time.monotonic()-start,status='success' if code==0 else 'failed');save();print(label,row['status'],round(row['seconds'],2),flush=True);return code
for case,options in [('cxxabi0-nortti',['-fno-rtti','-U_GLIBCXX_USE_CXX11_ABI','-D_GLIBCXX_USE_CXX11_ABI=0'])]:
 # Wrapper only changes the generated target compiler options after the fixed project declares its targets.
 # No xollvm file/patch/LLVM installation is edited; appended options win over imported LLVM defaults.
 wrapper=work/(case+'-wrapper');wrapper.mkdir();text='cmake_minimum_required(VERSION 3.20)\nproject(candidate C CXX)\nadd_subdirectory("'+str(source)+'" fixed-source)\ntarget_compile_options(Obfuscator PRIVATE '+' '.join(options)+')\n';(wrapper/'CMakeLists.txt').write_text(text);shutil.copyfile(wrapper/'CMakeLists.txt',rec/(case+'-wrapper.cmake'))
 build=work/(case+'-build');cmd=['cmake','-S',str(wrapper),'-B',str(build),'-G','Ninja','-DLLVM_DIR='+str(sdk/'lib/cmake/llvm'),'-DCMAKE_C_COMPILER='+str(sdk/'bin/clang'),'-DCMAKE_CXX_COMPILER='+str(sdk/'bin/clang++'),'-D_AES_CLANG_EXE='+str(sdk/'bin/clang'),'-DOBF_ENABLE_RDTSC_STRETCH=OFF','-DCMAKE_BUILD_TYPE=Release']
 if run(case+'-configure',cmd,120):continue
 for f in ['CMakeCache.txt','build.ninja']:shutil.copyfile(build/f,rec/(case+'-'+f))
 if run(case+'-build',['cmake','--build',str(build),'-j','2']):continue
 plugin=build/'fixed-source/Obfuscator.so'
 if plugin.is_file():dest=work/(case+'.so');shutil.copyfile(plugin,dest);rows[-1].update(plugin=str(dest),plugin_sha256=sha(dest));save()
for entry in files:assert sha(original/entry['path'])==entry['sha256'] and sha(source/entry['path'])==entry['sha256']
save(True)
