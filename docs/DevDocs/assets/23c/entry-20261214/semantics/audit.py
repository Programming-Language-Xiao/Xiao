"""Check complete actual CLI matrices, identity counts and refusal protection."""
import hashlib,json,pathlib
P=pathlib.Path;root=P(__file__).resolve().parent;checks=[]
for platform in ['windows','linux']:
 directory=root/(platform+'-full');j=json.loads((directory/'summary.json').read_text());assert j['complete']
 rows=j['records'];initial=[r for r in rows if not r['repeat']];assert len(initial)==160
 assert len({(r['source'],r['level'],tuple(r['passes'])) for r in initial})==160
 bycase={r['case']:r for r in rows};goldens={}
 for r in initial:
  assert r['finished'] and r['status'] in ['success','rejected'],r['case']
  if not r['passes']:
   assert r['status']=='success';goldens[(r['source'],r['level'])]=(r['runtime_exit'],r['stdout_hex'],r['stderr_hex'])
 for r in initial:
  if r['status']=='rejected':
   assert r['code'] in ['X11-CLI-OBF-007','X11-CLI-OBF-008']
   assert all(r[k] for k in ['old_preserved','no_new_ir','no_new_success_cache'])
  elif r['passes']:
   assert r['semantic_equal'] and r['cache_hit'] is False and r['identity_readback']
   assert (r['runtime_exit'],r['stdout_hex'],r['stderr_hex'])==goldens[(r['source'],r['level'])]
   assert all(r['counts'][p]>0 for p in r['passes'])
   repeat=bycase[r['case']+'-repeat'];assert repeat['status']=='success' and repeat['cache_hit'] is True and repeat['exe_sha256']==r['exe_sha256']
   identity=json.loads((directory/r['case']/'identity.json').read_text());assert identity['config']['passes']==r['passes']
   assert identity['report']==r['effectiveness']
  for file,key in [('run.stdout.log','stdout_hex'),('run.stderr.log','stderr_hex')]:
   if key in r:assert (directory/r['case']/file).read_bytes().hex()==r[key]
 checks.append(dict(platform=platform,initial=160,repeats=len(rows)-160,success=sum(r['status']=='success' for r in initial),rejected=sum(r['status']=='rejected' for r in initial),semantic_mismatches=0))
left=json.loads((root/'windows-full/summary.json').read_text());right=json.loads((root/'linux-full/summary.json').read_text())
shape=lambda j:{r['case']:(r['status'],r.get('code'),r.get('counts')) for r in j['records']}
differences=[case for case,value in shape(left).items() if shape(right).get(case)!=value]
write=dict(checks=checks,platform_status_count_differences=differences,passed=True,complete_is_not_r4_closure=True,release_authorized=False)
(root/'audit.json').write_text(json.dumps(write,indent=2)+'\n');print(json.dumps(write))
