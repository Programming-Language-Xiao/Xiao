"""Record 23C-C2 Windows documentation/type/syntax/fmt checks without overwriting v3 logs."""
import json,pathlib,shutil,subprocess,time,sys
r=pathlib.Path(__file__).resolve().parent;repo=r.parents[6];out=r/'checks';out.mkdir(exist_ok=True)
commands=[
 ('typecheck-v4',[shutil.which('bun'),'x','tsc','--noEmit','-p','tsconfig.json']),
 ('ts-focused-v4',[shutil.which('bun'),'test','cli/ts/src/commands/parser.test.ts','cli/ts/src/commands/index.test.ts']),
 ('docs-v4',[shutil.which('bun'),'run','check:docs']),
 ('usedocs-v4',[shutil.which('bun'),'run','check:usedocs']),
 ('layout-v4',[shutil.which('bun'),'run','check:layout']),
 ('rust-fmt-v4',[shutil.which('cargo'),'fmt','--manifest-path','core/rust/Cargo.toml','--all','--check']),
 ('python-syntax-v4',[sys.executable,'-m','py_compile',*[str(r/n) for n in ['probe.py','probe-capabilities.py','probe-example.py','cleanup-v4.py','verify-v4.py','check-v4.py']]])]
rows=[]
for name,argv in commands:
 start=time.monotonic()
 with (out/(name+'.log')).open('wb') as log:
  p=subprocess.run(argv,cwd=repo,stdout=log,stderr=subprocess.STDOUT,timeout=180)
 rows.append(dict(name=name,argv=argv,exit=p.returncode,seconds=time.monotonic()-start));(out/'v4-checks.json').write_text(json.dumps(rows,indent=2)+'\n')
print(json.dumps(rows))
sys.exit(1 if any(x['exit'] for x in rows) else 0)
