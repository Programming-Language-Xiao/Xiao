"""Record 23C-TLS-PASSES v6 checks without overwriting earlier logs."""
import json,os,pathlib,shutil,subprocess,time,sys
r=pathlib.Path(__file__).resolve().parent;repo=r.parents[6];out=r/'checks';out.mkdir(exist_ok=True)
windows=os.name=='nt';suffix='v6' if windows else 'linux-v6';scripts=['probe-v6.py','probe-capabilities-v6.py','verify-v6.py','cleanup-v6.py','check-v6.py']
if windows:
 commands=[
  ('typecheck-v6',[shutil.which('bun'),'x','tsc','--noEmit','-p','tsconfig.json'],None),
  ('ts-focused-v6',[shutil.which('bun'),'test','cli/ts/src/commands/parser.test.ts','cli/ts/src/commands/index.test.ts'],None),
  ('docs-v6',[shutil.which('bun'),'run','check:docs'],None),
  ('usedocs-v6',[shutil.which('bun'),'run','check:usedocs'],None),
  ('layout-v6',[shutil.which('bun'),'run','check:layout'],None),
  ('rust-fmt-v6',[shutil.which('cargo'),'fmt','--manifest-path','core/rust/Cargo.toml','--all','--check'],None),
  ('rust-codegen-v6',[shutil.which('cargo'),'test','--offline','--locked','--manifest-path','core/rust/Cargo.toml','-p','xiao-codegen-llvm','--lib','-j','2'],None),
  ('rust-clippy-v6',[shutil.which('cargo'),'clippy','--offline','--locked','--manifest-path','core/rust/Cargo.toml','-p','xiao-codegen-llvm','--all-targets','-j','2','--','-D','warnings'],None),
  ('python-syntax-v6',[sys.executable,'-m','py_compile',*[str(r/n) for n in scripts]],None),
  ('verify-v6',[sys.executable,str(r/'verify-v6.py')],None),
 ]
else:
 env=os.environ.copy();env['CARGO_TARGET_DIR']='/root/23c6-build/target';env['PATH']='/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:'+env.get('PATH','')
 commands=[
  ('linux-ts-focused-v6',[shutil.which('bun') or '/root/23b2-tools/bun-linux-x64/bun','test','cli/ts/src/commands/parser.test.ts','cli/ts/src/commands/index.test.ts'],env),
  ('linux-python-syntax-v6',[sys.executable,'-m','py_compile',*[str(r/n) for n in scripts]],env),
  ('linux-rust-fmt-v6',[shutil.which('cargo'),'fmt','--manifest-path','core/rust/Cargo.toml','--all','--check'],env),
  ('linux-rust-codegen-v6',[shutil.which('cargo'),'test','--offline','--locked','--manifest-path','core/rust/Cargo.toml','-p','xiao-codegen-llvm','--lib','-j','2'],env),
  ('linux-usedocs-v6',[shutil.which('bun') or '/root/23b2-tools/bun-linux-x64/bun','run','check:usedocs'],env),
 ]
rows=[]
for name,argv,env in commands:
 start=time.monotonic()
 with (out/(name+'.log')).open('wb') as log:
  p=subprocess.run(argv,cwd=repo,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=900)
 rows.append(dict(name=name,argv=argv,exit=p.returncode,seconds=time.monotonic()-start));(out/(suffix+'-checks.json')).write_text(json.dumps(rows,indent=2)+'\n')
print(json.dumps(rows))
sys.exit(1 if any(x['exit'] for x in rows) else 0)
