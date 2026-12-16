"""Record 23C-TLS-EDGE checks without overwriting earlier logs."""
import json,os,pathlib,shutil,subprocess,time,sys
r=pathlib.Path(__file__).resolve().parent;repo=r.parents[6];out=r/'checks';out.mkdir(exist_ok=True)
windows=os.name=='nt';suffix='edge' if windows else 'linux-edge';scripts=['probe-edge.py','verify-edge.py','cleanup-edge.py','check-edge.py']
fixture_target=os.environ.get('XIAO_EDGE_FIXTURE_TARGET',('D:/Temp/23c-edge-worker/target-fixture-win' if windows else '/root/23c-edge-fixture-target'))
if windows:
 commands=[
  ('typecheck-edge',[shutil.which('bun'),'x','tsc','--noEmit','-p','tsconfig.json'],None),
  ('ts-focused-edge',[shutil.which('bun'),'test','cli/ts/src/commands/parser.test.ts','cli/ts/src/commands/index.test.ts'],None),
  ('docs-edge',[shutil.which('bun'),'run','check:docs'],None),
  ('usedocs-edge',[shutil.which('bun'),'run','check:usedocs'],None),
  ('layout-edge',[shutil.which('bun'),'run','check:layout'],None),
  ('rust-fmt-edge',[shutil.which('cargo'),'fmt','--manifest-path','core/rust/Cargo.toml','--all','--check'],None),
  ('rust-fixture-test-edge',[shutil.which('cargo'),'test','--offline','--locked','--release','--manifest-path','core/rust/Cargo.toml','-p','xiao-runtime-http','--features','xiao-runtime-http/b8-evidence','--lib','-j','2','--','b8_'],dict(os.environ,CARGO_TARGET_DIR=fixture_target)),
  ('python-syntax-edge',[sys.executable,'-m','py_compile',*[str(r/n) for n in scripts]],None),
  ('verify-edge',[sys.executable,str(r/'verify-edge.py')],None),
 ]
else:
 env=os.environ.copy();env['PATH']='/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:'+env.get('PATH','');env['CARGO_TARGET_DIR']=fixture_target
 commands=[
  ('linux-ts-focused-edge',[shutil.which('bun') or '/root/23b2-tools/bun-linux-x64/bun','test','cli/ts/src/commands/parser.test.ts','cli/ts/src/commands/index.test.ts'],env),
  ('linux-python-syntax-edge',[sys.executable,'-m','py_compile',*[str(r/n) for n in scripts]],env),
  ('linux-rust-fmt-edge',[shutil.which('cargo') or '/root/.cargo/bin/cargo','fmt','--manifest-path','core/rust/Cargo.toml','--all','--check'],env),
  ('linux-rust-fixture-test-edge',[shutil.which('cargo') or '/root/.cargo/bin/cargo','test','--offline','--locked','--release','--manifest-path','core/rust/Cargo.toml','-p','xiao-runtime-http','--features','xiao-runtime-http/b8-evidence','--lib','-j','2','--','b8_'],env),
  ('linux-usedocs-edge',[shutil.which('bun') or '/root/23b2-tools/bun-linux-x64/bun','run','check:usedocs'],env),
 ]
rows=[]
for name,argv,env in commands:
 start=time.monotonic()
 with (out/(name+'.log')).open('wb') as log:
  p=subprocess.run(argv,cwd=repo,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=1200)
 rows.append(dict(name=name,argv=argv,exit=p.returncode,seconds=time.monotonic()-start));(out/(suffix+'-checks.json')).write_text(json.dumps(rows,indent=2)+'\n',encoding='utf-8')
print(json.dumps(rows))
sys.exit(1 if any(x['exit'] for x in rows) else 0)
