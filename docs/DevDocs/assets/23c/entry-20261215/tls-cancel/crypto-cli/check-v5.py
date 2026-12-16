"""Record 23C-TLS-PASSES v5 checks without overwriting earlier logs."""
import json,os,pathlib,shutil,subprocess,time,sys
r=pathlib.Path(__file__).resolve().parent;repo=r.parents[6];out=r/'checks';out.mkdir(exist_ok=True)
windows=os.name=='nt';suffix='v5' if windows else 'linux-v5';scripts=['probe-v5.py','probe-capabilities-v5.py','verify-v5.py','cleanup-v5.py','check-v5.py','diagnose-sub.py']
if windows:
 commands=[
  ('typecheck-v5',[shutil.which('bun'),'x','tsc','--noEmit','-p','tsconfig.json']),
  ('ts-focused-v5',[shutil.which('bun'),'test','cli/ts/src/commands/parser.test.ts','cli/ts/src/commands/index.test.ts']),
  ('docs-v5',[shutil.which('bun'),'run','check:docs']),
  ('usedocs-v5',[shutil.which('bun'),'run','check:usedocs']),
  ('layout-v5',[shutil.which('bun'),'run','check:layout']),
  ('rust-fmt-v5',[shutil.which('cargo'),'fmt','--manifest-path','core/rust/Cargo.toml','--all','--check']),
  ('python-syntax-v5',[sys.executable,'-m','py_compile',*[str(r/n) for n in scripts]]),
  ('verify-v5',[sys.executable,str(r/'verify-v5.py')]),
 ]
else:
 commands=[
  ('linux-ts-focused-v5',[shutil.which('bun'),'test','cli/ts/src/commands/parser.test.ts','cli/ts/src/commands/index.test.ts']),
  ('linux-python-syntax-v5',[sys.executable,'-m','py_compile',*[str(r/n) for n in scripts]]),
 ]
rows=[]
for name,argv in commands:
 start=time.monotonic()
 with (out/(name+'.log')).open('wb') as log:
  p=subprocess.run(argv,cwd=repo,stdout=log,stderr=subprocess.STDOUT,timeout=240)
 rows.append(dict(name=name,argv=argv,exit=p.returncode,seconds=time.monotonic()-start));(out/(suffix+'-checks.json')).write_text(json.dumps(rows,indent=2)+'\n')
print(json.dumps(rows))
sys.exit(1 if any(x['exit'] for x in rows) else 0)
