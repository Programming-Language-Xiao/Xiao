"""Replay observed fixed-linker argv, changing only transient output/object locations."""
import json,os,pathlib,subprocess
P=pathlib.Path;rec=P(__file__).parent/'windows-http-1b';j=json.loads((rec/'diagnosis.json').read_text());c=j['captured'][-1];work=P('D:/Temp/23c1b-http');rows=[]
for label,extra in [('fixed-link',[]),('fixed-link-iphlpapi',['D:/Windows Kits/10/Lib/10.0.28000.0/um/x64/iphlpapi.lib'])]:
 argv=[c['object_copies'].get(a,a) for a in c['argv']]
 argv=[('/out:'+str(work/(label+'.exe'))) if a.lower().startswith(('/out:','-out:')) else ('/MAP:'+str(work/(label+'.map'))) if a.lower().startswith('/map:') else a for a in argv]+extra
 env={'SystemRoot':'C:/Windows','WINDIR':'C:/Windows','PATH':'C:/Windows/System32','TEMP':os.environ['TEMP'],'TMP':os.environ['TEMP']}
 r=subprocess.run(argv,env=env,cwd=P(argv[0]).parent,capture_output=True,timeout=90)
 (rec/(label+'.stdout.log')).write_bytes(r.stdout);(rec/(label+'.stderr.log')).write_bytes(r.stderr)
 rows.append(dict(case=label,argv=argv,exit=r.returncode,scope='independent diagnostic replay; not actual CLI acceptance'))
(rec/'link-replay.json').write_text(json.dumps(rows,indent=2)+'\n');print([(r['case'],r['exit']) for r in rows])
