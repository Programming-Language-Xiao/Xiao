"""Rebuild fixed xollvm source under real alternate RTTI/EH flags, outside fixed cache."""
import argparse,json,os,pathlib,subprocess,time
P=pathlib.Path
def main():
 p=argparse.ArgumentParser()
 for k in ['source','work','sdk','receipt']:p.add_argument('--'+k,required=True)
 a=p.parse_args();rec=P(a.receipt);rec.mkdir(parents=True,exist_ok=True);rows=[]
 for name,flags in [('rtti-off','-fno-rtti'),('eh-off','-fno-exceptions')]:
  build=P(a.work)/name;row=dict(case=name,requested_flags=flags,status='failed');rows.append(row)
  env=os.environ.copy();env['PATH']=str(P(a.sdk)/'bin')+os.pathsep+env['PATH']
  cmd=['cmake','-S',a.source,'-B',str(build),'-G','Ninja','-DLLVM_DIR='+str(P(a.sdk)/'lib/cmake/llvm'),'-DCMAKE_C_COMPILER='+str(P(a.sdk)/'bin/gcc.exe'),'-DCMAKE_CXX_COMPILER='+str(P(a.sdk)/'bin/g++.exe'),'-D_AES_CLANG_EXE='+str(P(a.sdk)/'bin/clang.exe'),'-DOBF_ENABLE_RDTSC_STRETCH=OFF','-DCMAKE_BUILD_TYPE=Release','-DCMAKE_CXX_FLAGS='+flags,'-DLLVM_ENABLE_RTTI='+('OFF' if name=='rtti-off' else 'ON'),'-DLLVM_ENABLE_EH='+('OFF' if name=='eh-off' else 'ON')]
  try:
   for step,argv in [('configure',cmd),('build',['cmake','--build',str(build),'-j','2'])]:
    start=time.monotonic();r=subprocess.run(argv,env=env,capture_output=True,timeout=1800);(rec/(name+'-'+step+'.stdout.log')).write_bytes(r.stdout);(rec/(name+'-'+step+'.stderr.log')).write_bytes(r.stderr);row[step+'_argv']=argv;row[step+'_exit']=r.returncode;row[step+'_seconds']=time.monotonic()-start;assert r.returncode==0
   row.update(status='built',plugin_sha256=__import__('hashlib').sha256((build/'Obfuscator.dll').read_bytes()).hexdigest(),plugin=str(build/'Obfuscator.dll'),note='Built is not product load evidence; matched manifest/core probe required')
  except Exception as error:row['reason']=str(error) or 'Actual CMake/compiler configuration rejected'
  (rec/'build-matrix.json').write_text(json.dumps(dict(records=rows,complete=False,release_authorized=False),indent=2)+'\n')
 (rec/'build-matrix.json').write_text(json.dumps(dict(records=rows,complete=True,release_authorized=False),indent=2)+'\n')
if __name__=='__main__':main()
