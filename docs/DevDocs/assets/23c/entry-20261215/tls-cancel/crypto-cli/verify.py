"""Record local CLI/type/doc checks without masking failures."""
import json,os,pathlib,shutil,subprocess,time
r=pathlib.Path(__file__).resolve().parent;repo=r.parents[6];out=r/'checks';out.mkdir(exist_ok=True);env=os.environ.copy();env['PSExecutionPolicyPreference']='Bypass';env['PATH']='D:/Program Dev/Git/ucrt64/bin;D:/Program Dev/Git/usr/bin;'+env['PATH'];rows=[]
for name,argv in [('ts-typecheck',[shutil.which('bun'),'x','tsc','--noEmit','-p','tsconfig.json']),('ts-tests',[shutil.which('bun'),'test','cli/ts']),('docs',[shutil.which('bun'),'run','check:docs']),('usedocs',[shutil.which('bun'),'run','check:usedocs']),('layout',[shutil.which('bun'),'run','check:layout'])]:
 begin=time.monotonic()
 with (out/(name+'.log')).open('wb') as log:
  result=subprocess.run(argv,cwd=repo,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=600)
 rows.append(dict(name=name,argv=argv,exit=result.returncode,seconds=time.monotonic()-begin));(out/'summary.json').write_text(json.dumps(rows,indent=2)+'\n')
