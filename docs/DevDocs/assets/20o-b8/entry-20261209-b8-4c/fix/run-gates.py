import json, os, pathlib, subprocess, time
root=pathlib.Path.cwd()
out=root/'docs/DevDocs/assets/20o-b8/entry-20261209-b8-4c/fix/logs'
env=dict(os.environ,CMAKE=r'D:\Program Files\Microsoft Visual Studio\18\Community\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe',CMAKE_GENERATOR='Ninja',CARGO_TERM_COLOR='never')
commands=[('fmt',['cargo','fmt','--all','--manifest-path','core/rust/Cargo.toml','--','--check']),('docs',['bun','run','check:docs']),('usedocs',['bun','run','check:usedocs']),('layout',['bun','run','check:layout']),('coverage',['bun','run','check:coverage']),('typescript',['bun','x','tsc','--noEmit','-p','tsconfig.json']),('clippy',['cargo','clippy','--locked','--manifest-path','core/rust/Cargo.toml','--workspace','--all-targets','--','-D','warnings']),('workspace',['cargo','test','--locked','--manifest-path','core/rust/Cargo.toml','--workspace','--no-fail-fast']),('benchmark',['cargo','test','--locked','--manifest-path','tests/benchmarks/Cargo.toml','--no-fail-fast']),('lock',['bun','run','check:lock']),('actionlint',[os.path.join(os.environ['TEMP'],'b8-4c-actionlint','actionlint.exe')]),('diff-check',['git','diff','--check'])]
results=[]
for name,cmd in commands:
 start=time.time()
 with (out/(name+'.stdout.log')).open('wb') as stdout,(out/(name+'.stderr.log')).open('wb') as stderr:
  try: code=subprocess.run(cmd,env=env,stdout=stdout,stderr=stderr,timeout=3600).returncode
  except Exception as error: stderr.write(str(error).encode()); code=125
 (out/(name+'.exit')).write_text(str(code)+'\n')
 results.append(dict(name=name,argv=cmd,exit=code,seconds=round(time.time()-start,2)))
 (out/'gates.json').write_text(json.dumps(results,indent=2))
 print(name,code,flush=True)
