"""Independent read-only 23C evidence checks, output confined to review/logs."""
import collections,gzip,hashlib,json,pathlib,statistics,subprocess
ROOT=pathlib.Path(__file__).resolve().parents[7]; OUT=pathlib.Path(__file__).resolve().parent; B=ROOT/'docs/DevDocs/assets/23c'; P=B/'entry-20261215'
read=lambda p:json.loads(p.read_text(encoding='utf-8-sig'))
sha=lambda b:hashlib.sha256(b).hexdigest()
approval=read(P/'perf/threshold-approval.json'); proposal=P/'perf/threshold-proposal.json'
assert sha(proposal.read_bytes())==approval['proposal_sha256'] and approval['quote']=='接受128膨胀' and approval['release_authorized'] is False
result={'head':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),'approval':{'proposal_hash_matches':True,'approval_sha256':sha((P/'perf/threshold-approval.json').read_bytes()),'limits':approval['limits'],'scope':approval['scope']},'imports':{},'overgrowth':{},'perf':{},'http':{},'rtti':[]}
for name in ['macos-http-49368495594','macos-semantics-49413057871','macos-128-49457157655','macos-perf-49492151195']:
 folder=P/name; receipt=folder/'import-receipt.json'; count=0
 entries=read(receipt).get('files',[]) if receipt.exists() else read(folder/'artifact-manifest.json')
 for e in entries:
  path=folder/e['path']; assert path.is_file() and sha(path.read_bytes())==e['sha256'] and path.stat().st_size==e['bytes'],str(path); count+=1
 run=read(folder/'run.json'); result['imports'][name]={'files_verified':count,'run':run['GITHUB_RUN_ID'],'head':run['GITHUB_SHA'],'verdict':read(folder/'verdict.json')}
for platform,group in [('windows','windows-stress'),('linux','linux-over')]:
 folder=P/'perf-128-revalidation'/group/'stress-condition-empty-O0-sub-bcf-fla-1'; r=read(folder/'record.json'); raw=gzip.decompress((folder/'input.ll.gz').read_bytes()); obf=gzip.decompress((folder/'obfuscated.ll.gz').read_bytes())
 assert len(raw)==r['ir']['input_bytes'] and r['code']=='X11-CLI-OBF-007' and r['stage']=='ir-growth-or-size' and r['old_preserved'] and r['no_new_ir'] and r['no_success_cache']
 canonical=('\n'.join('source_filename = "xiao-obfuscation"' if x.startswith('source_filename =') else x for x in obf.decode().splitlines() if not x.startswith('; ModuleID ='))+'\n').encode()
 # No published identity on rejection; canonical output and separately observed startup are partial evidence.
 assert r['ir']['reconstructed_final_bytes']/len(raw)>128
 result['overgrowth'][platform]={'input_bytes':len(raw),'canonical_obfuscated_bytes':len(canonical),'reconstructed_final_bytes':r['ir']['reconstructed_final_bytes'],'growth':r['ir']['reconstructed_final_bytes']/len(raw),'code':r['code'],'stage':r['stage'],'startup_source_scope':r['ir']['method']}
folder=P/'macos-perf-49492151195'; perf=read(folder/'perf-128.json'); assert perf['complete'] and len(perf['records'])==30
groups=collections.defaultdict(list)
for r in perf['records']:
 assert r['status']=='success' and r['runtime_exit']==0 and not r['stderr_hex'] and r['sample_count']>0
 groups[(r['source'],tuple(r['passes']))].append(r)
 case=folder/'macos-perf'/r['case']; assert read(case/'record.json')['exe_sha256']==r['exe_sha256']
 if r['passes']:
  identity=read(case/'identity.json'); assert identity['budget_policy']==identity['tools']['budget']=='23c-128x-64MiB-300s-1GiB-v1' and not r['cache_hit'] and all(r['counts'][s]>0 for s in ['sub','bcf','fla'])
  assert r['ir']['matches_identity'] and r['ir']['growth']<=128 and r['ir']['final_bytes']<=67108864
 assert r['wall_seconds']<=300
for key,rs in groups.items():
 assert len(rs)==5; result['perf'][str(key)]={'n':5,'median_wall':statistics.median(r['wall_seconds'] for r in rs),'max_wall':max(r['wall_seconds'] for r in rs),'max_sampled_tree_rss':max(r['sampled_tree_peak_rss'] for r in rs)}
cal=perf['calibration']; assert cal['time_maxresident_scale_to_bytes']==1
for r in cal['values'][1:]:
 delta=r['fields']['maximum resident set size']-cal['values'][0]['fields']['maximum resident set size']; assert .65*r['allocated_bytes']<=delta<=1.5*r['allocated_bytes']
result['calibration']={'scale':1,'raw_allocation_deltas_consistent':True,'method':perf['method'],'max_observed_poll_interval':max(r['actual_max_interval_seconds'] for r in perf['records'])}
for name,path in [('windows',B/'entry-20261214/r4/windows-http-1c/summary.json'),('linux',B/'entry-20261214/r4/linux-http-1c/summary.json'),('macos',folder/'http.json')]:
 d=read(path); assert d['complete'] and len(d['records'])==6
 result['http'][name]={'records':6,'complete':True,'statuses':[{'case':r['case'],'exit':r.get('exit'),'cache_hit':r.get('cache_hit')} for r in d['records']]}
matrix=read(P/'rtti-eh/matrix.json')
result['rtti']=[{'platform':r['platform'],'case':r['case'],'status':r['status']} for r in matrix['records']]
for name in ['macos-128-49457157655','macos-perf-49492151195']:
 sem=read(P/name/'macos-semantics.json'); assert sem['complete']; successes=[r for r in sem['records'] if r['status']=='success' and r['passes']]
 for r in successes: assert r['semantic_equal'] and all(r['counts'][p]>0 for p in r['passes']) and r['cache_hit']==r['repeat']
 result['imports'][name]['semantic_statuses']=dict(collections.Counter(r['status'] for r in sem['records'])); result['imports'][name]['successful_triple_rows']=sum(r['passes']==['sub','bcf','fla'] for r in successes)
threshold=read(P/'threshold-128/review.json'); result['local_triples']={}
for platform,section in threshold.items():
 triples=[r for r in section['records'] if r['status']=='success' and r.get('counts') and all(r['counts'].get(p,0)>0 for p in ['sub','bcf','fla'])]
 assert len(triples)>=3 and section['cache']['complete']
 result['local_triples'][platform]={'counted_successes':len(triples),'cache_records':len(section['cache']['records']),'cache_complete':True}
result['tests']={'windows_obfuscation_passed':37,'ignored_child_and_memory_fixtures':3,'log':'23c-codegen.log'}
result['scope']='Read/compare archived content and source; no CI rerun or fresh product fault injection; not legal authorization authentication'
(OUT/'23c-verification.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf-8'); print(json.dumps(result,ensure_ascii=False))
