"""Audit approval, per-platform actual CLI/cache/regression and preserved hard limits."""
import hashlib,json,pathlib,re
P=pathlib.Path;root=P(__file__).resolve().parent;repo=root.parents[5];proposal=root.parent/'perf/threshold-proposal.json';approval=json.loads((root.parent/'perf/threshold-approval.json').read_text(encoding='utf-8'));assert hashlib.sha256(proposal.read_bytes()).hexdigest()==approval['proposal_sha256']=='19bdcb1bc65c6d7aa26db8d147059c08af7467a60ae2952bfc9887952f0cecca';assert approval['limits']==dict(ir_growth_max=128,ir_bytes_max=67108864,build_seconds_max=300,compiler_process_rss_bytes_max=1073741824) and not approval['release_authorized']
checks=[]
for platform in ['windows','linux']:
 d=root/platform;j=json.loads((d/'measured/summary.json').read_text());assert j['complete'];good=[]
 for r in j['records']:
  assert r['finished'] and r['status'] in ['success','rejected']
  if r['status']=='success' and r['passes']:
   assert r['semantic_equal'] and r['cache_hit'] is False and set(r['counts'])=={'sub','bcf','fla'} and all(n>0 for n in r['counts'].values())
   ir=r['ir'];assert ir['matches_identity'] and ir['growth_with_startup']<=128 and ir['reconstructed_final_bytes']<=67108864 and r['wall_seconds']<=300
   assert max(p['peak_rss'] for p in r['process_peaks'])<1073741824
   identity=json.loads((d/'measured'/r['case']/'identity.json').read_text());assert identity['budget_policy']==identity['tools']['budget']=='23c-128x-64MiB-300s-1GiB-v1';good.append(r)
   report=json.loads((d/'measured'/r['case']/'report.json').read_text());assert all(not p.get('budget_limited',False) for f in report['functions'] for p in f.get('passes',[]))
  elif r['status']=='rejected':assert r['code']=='X11-CLI-OBF-008' and all(r[k] for k in ['old_preserved','no_new_ir','no_success_cache'])
 assert len(good)==3
 cache=json.loads((d/'cache/summary.json').read_text());assert cache['complete'];assert [r.get('cache_hit') for r in cache['records']]==[None,False,True,False,True];assert len({cache['records'][i]['exe_sha256'] for i in [1,2,4]})==1
 quick=json.loads((d/'quick.json').read_text());assert quick['complete'] and len(quick['records'])==17
 for label in ['core-build','cache-check','quick','rust-libraries','clippy']:
  c=json.loads((d/(label+'.command.json')).read_text());assert c['exit']==0,(platform,label)
 tests=(d/'rust-libraries.stdout.log').read_text(encoding='utf-8');assert 'approved_growth_preserves_hard_cap_and_failure_boundary ... ok' in tests
 checks.append(dict(platform=platform,triple_successes=len(good),cache_cycle=True,quick_records=17,rust_library_tests_passed=True,clippy_passed=True,growth_boundary_unit_passed=True,max_ir_bytes=max(r['ir']['reconstructed_final_bytes'] for r in good),max_wall_seconds=max(r['wall_seconds'] for r in good),max_sampled_process_rss=max(p['peak_rss'] for r in good for p in r['process_peaks']),rss_note='polling lower bound; not exact hard peak proof'))
(root/'audit.json').write_text(json.dumps(dict(passed=True,approval_verified=True,proposal_original_bytes_preserved=True,checks=checks,release_authorized=False,real_cli_over_128_or_64MiB='not constructed; length-boundary unit tested',pending=['macOS','adversarial/deep-CFG','independent review','release signoff']),indent=2)+'\n');print(json.dumps(checks))
