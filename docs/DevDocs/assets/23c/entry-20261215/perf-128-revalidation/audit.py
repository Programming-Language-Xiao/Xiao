"""Audit new five-cold/stress evidence and distinguish true growth refusals."""
import collections,gzip,hashlib,json,pathlib
P=pathlib.Path;r=P(__file__).resolve().parent;approval=r.parent/'perf/threshold-approval.json';assert hashlib.sha256(approval.read_bytes()).hexdigest()=='70a8f13919d9484ab08e93ee091b97d31f5bda0ed3809bb65d97a043a3785f1a';checks=[];over=[]
for platform in ['windows','linux']:
 for group in (['cold','stress'] if platform=='windows' else ['cold','stress','over']):
  d=r/(platform+'-'+group);j=json.loads((d/'summary.json').read_text());assert j['complete'];cells=collections.defaultdict(list)
  for row in j['records']:
   assert row['finished'] and row['status'] in ['success','rejected'],row['case'];cells[(row['source'],tuple(row['passes']))].append(row)
   samples=[json.loads(s) for s in gzip.open(d/row['case']/'rss-samples.jsonl.gz','rt')];assert len(samples)==row['sample_count'];assert max(s['tree_rss'] for s in samples)==row['sampled_tree_peak_rss']
   if row['status']=='success':
    assert row['runtime_exit']==0
    if row['passes']:
     assert row['semantic_equal'] and row['cache_hit'] is False and all(row['counts'][p]>0 for p in row['passes']);ir=row['ir'];assert ir['matches_identity'] and ir['growth_with_startup']<=128 and ir['reconstructed_final_bytes']<=67108864 and row['wall_seconds']<=300
     identity=json.loads((d/row['case']/'identity.json').read_text());assert identity['budget_policy']==identity['tools']['budget']=='23c-128x-64MiB-300s-1GiB-v1'
   else:
    assert all(row[k] for k in ['old_preserved','no_new_ir','no_success_cache'])
    if row['code']=='X11-CLI-OBF-007' and row['stage']=='ir-growth-or-size':
     assert row['ir']['growth_with_startup']>128 or row['ir']['reconstructed_final_bytes']>67108864;over.append(dict(platform=platform,case=row['case'],ir=row['ir'],code=row['code'],stage=row['stage']))
  if group=='cold':
   assert len(cells)==10 and len(j['records'])==50
   for rows in cells.values():assert sorted(x['trial'] for x in rows)==[1,2,3,4,5]
  checks.append(dict(platform=platform,group=group,records=len(j['records']),status=dict(collections.Counter(x['status'] for x in j['records'])),semantic_mismatches=0,max_observed_process_rss=max(p['peak_rss'] for row in j['records'] for p in row['process_peaks']),max_wall_seconds=max(row['wall_seconds'] for row in j['records'])))
assert len(over)>=2
(r/'audit.json').write_text(json.dumps(dict(passed=True,approval_original_bytes_preserved=True,checks=checks,real_over_growth_refusals=over,real_over_64MiB='not constructed; historical product length unit remains boundary evidence',rss_scope='sampling lower bound; product enforcement unchanged',release_authorized=False),indent=2)+'\n');print(json.dumps(checks))
