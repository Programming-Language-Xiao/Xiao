import pathlib,json,subprocess,os
root=pathlib.Path.cwd(); out=root/'docs/DevDocs/assets/20o-b8/entry-20261209-b8-4c'
art=pathlib.Path(os.environ['TEMP'])/'b8-4c-artifacts'
rows=[]
for platform in art.iterdir():
 validation=platform/'validation'
 if not validation.exists(): continue
 dest=out/'ci-tutorials'/platform.name; dest.mkdir(parents=True,exist_ok=True)
 for name in ['b8_3a_http_vm','carrier-b8_3b_native_tutorials']:
  for p in validation.glob(name+'.*'):
   if p.is_file(): (dest/p.name).write_bytes(p.read_bytes())
 for p in (validation/'tutorials').glob('*/run.json'):
  d=json.loads(p.read_bytes()); case=p.parent.name
  golden=(root/'tests/fixtures/docs/http'/((case.split('-std')[0])+'.stdout')).read_bytes().replace(b'\r\n',b'\n')
  stdout=(p.parent/'stdout.bin').read_bytes(); stderr=(p.parent/'stderr.bin').read_bytes()
  assert stdout==golden and not stderr and d['exit']==0
  target=dest/case; target.mkdir(exist_ok=True)
  for f in ['run.json','stdout.bin','stderr.bin']:(target/f).write_bytes((p.parent/f).read_bytes())
  rows.append(dict(artifact=platform.name,case=case,exit=0,stdout_exact=True,stderr_bytes=0))
(out/'ci-tutorials.json').write_text(json.dumps(rows,indent=2)+'\n')
print('validated native cases',len(rows))
