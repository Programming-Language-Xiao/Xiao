import os,subprocess,pathlib,json,time
out=pathlib.Path('docs/DevDocs/assets/20o-b8/entry-20261209-b8-4c/fix/logs')
env=dict(os.environ)
# Windows environment names are case insensitive; remove duplicate casing and MSYS directories.
path=env.get('PATH','')
for k in list(env):
 if k.upper()=='PATH': del env[k]
env['PATH']=';'.join(p for p in path.split(';') if not any(x in p.replace('\\','/').lower() for x in ['/git/usr/','/git/ucrt64/','/git/mingw64/']))
(out/'clean-environment.json').write_text(json.dumps({'PATH':env['PATH'],'removed':'Git usr/ucrt64/mingw64 directories; duplicate Path key'},indent=2))
start=time.time()
with (out/'cli-clean.log').open('wb') as f:
 r=subprocess.run(['bun','test'],cwd='cli/ts',env=env,stdout=f,stderr=subprocess.STDOUT)
(out/'cli-clean.exit').write_text(str(r.returncode))
print(r.returncode,time.time()-start)
