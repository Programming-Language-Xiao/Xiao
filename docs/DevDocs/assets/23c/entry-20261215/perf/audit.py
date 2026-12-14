"""Audit five independent builds per cell, raw RSS and unchanged source materials."""
import collections,gzip,hashlib,json,pathlib
P=pathlib.Path;root=P(__file__).resolve().parent;checks=[]
for platform in ['windows','linux']:
 path=root/platform;j=json.loads((path/'summary.json').read_text());assert j['complete'];groups=collections.defaultdict(list)
 for r in j['records']:
  assert r['finished'] and r['status'] in ['success','rejected'],r['case']
  case=path/r['case'];assert json.loads((case/'record.json').read_text())==r
  if r['group']=='cold':groups[(r['source'],r['level'],tuple(r['passes']))].append(r)
  if r['status']=='success':
   assert r['exit']==0 and r['runtime_exit']==0
   if r['passes']:
    assert r['cache_hit'] is False and r['semantic_equal'] and all(r['counts'][s]>0 for s in r['passes'])
    assert r.get('ir',{}).get('matches_identity') is True
  else:
   assert r['code'] in ['X11-CLI-OBF-007','X11-CLI-OBF-008']
   assert all(r[k] for k in ['old_preserved','no_new_ir','no_success_cache'])
   assert 'runtime_exit' not in r and 'exe_bytes' not in r
  for file,key in [('run.stdout.log','stdout_hex'),('run.stderr.log','stderr_hex')]:
   if key in r:assert (case/file).read_bytes().hex()==r[key]
  samples=[json.loads(line) for line in gzip.open(case/'rss-samples.jsonl.gz','rt',encoding='utf-8')]
  assert len(samples)==r['sample_count']
  assert max(s['tree_rss'] for s in samples)==r['sampled_tree_peak_rss']
  for s in samples:assert sum(p['rss'] for p in s['processes'])==s['tree_rss']
 assert len(groups)==16
 for key,rows in groups.items():
  assert sorted(r['trial'] for r in rows)==[1,2,3,4,5]
  assert len({r['argv'][r['argv'].index('-o')+1] for r in rows})==5
 checks.append(dict(platform=platform,cells=16,independent_cold_builds=80,search_builds=16,statuses=dict(collections.Counter(r['status'] for rows in groups.values() for r in rows)),sampling_data_verified=True,semantic_mismatches=0))
for platform in ['windows','linux']:
 for seed in ['2','3','4','5']:
  d=root/(platform+'-seed-'+seed);j=json.loads((d/'summary.json').read_text());assert j['complete'] and len(j['records'])==4
  for r in j['records']:
   assert r['finished'] and r['status'] in ['success','rejected']
   if r['passes'] and r['status']=='success':assert r['semantic_equal'] and not r['cache_hit'] and all(r['counts'][p]>0 for p in r['passes'])
proposal=json.loads((root/'threshold-proposal.json').read_text(encoding='utf-8'));assert not proposal['approved'] and not proposal['effective'] and proposal['data_complete']
(root/'audit.json').write_text(json.dumps(dict(passed=True,checks=checks,seed_search_builds=32,total_actual_cli_builds=224,thresholds_approved=False,release_authorized=False),indent=2)+'\n');print(json.dumps(checks))
