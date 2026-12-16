"""Final checks after documentation correction; never overwrite first-run failures."""
import json,pathlib,shutil,subprocess,time
r=pathlib.Path(__file__).resolve().parent;repo=r.parents[6];out=r/'checks';rows=[]
commands=[('typecheck-final',[shutil.which('bun'),'x','tsc','--noEmit','-p','tsconfig.json']),('docs-final',[shutil.which('bun'),'run','check:docs']),('usedocs-final',[shutil.which('bun'),'run','check:usedocs']),('layout-final',[shutil.which('bun'),'run','check:layout'])]
for name,argv in commands:
 start=time.monotonic()
 with (out/(name+'.log')).open('wb') as log:p=subprocess.run(argv,cwd=repo,stdout=log,stderr=subprocess.STDOUT,timeout=180)
 rows.append(dict(name=name,argv=argv,exit=p.returncode,seconds=time.monotonic()-start));(out/'final-checks.json').write_text(json.dumps(rows,indent=2)+'\n')
print(json.dumps(rows))
