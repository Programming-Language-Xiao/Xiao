"""Record history evidence, without inferring authorship from repository license."""
import json
import pathlib
import subprocess

out=pathlib.Path(__file__).resolve().parent
src='D:/Temp/xiao-23a/xollvm'
rows=[]
for name in ['Flattening.cpp','BogusControlFlow.cpp','Substitution.cpp','Utils.cpp',
             'OpaqueUtils.cpp','aes_stub/aes_stub.c','LICENSE','registration/PluginEntry.cpp']:
    args=['git','-C',src,'log','--follow','--format=%H %aI %an <%ae> %s','--',name]
    p=subprocess.run(args,capture_output=True,encoding='utf8',errors='replace')
    rows.append(dict(path=name,argv=args,exit=p.returncode,history=p.stdout.splitlines(),
                     verdict='history evidence only; imported origin/notice closure unsigned'))
(out/'provenance-history.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2),encoding='utf8')
