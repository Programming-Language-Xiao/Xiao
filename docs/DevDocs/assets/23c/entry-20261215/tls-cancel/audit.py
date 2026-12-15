"""Audit observed actual CLI outcomes, never relabel blocked TLS as handshake evidence."""
import gzip,hashlib,json,pathlib,re
P=pathlib.Path;r=P(__file__).resolve().parent;results=[];goldens={}
expected={'http-success':(0,None),'http-timeout':(3,'HTTP_TIMEOUT'),'http-peer-close':(3,'HTTP_PROTOCOL'),'http-cancel':(2,'X09-DRIVER-001'),'resources':(0,None),'server':(0,None),'server-discard':(0,None),'server-exit-drain':(0,None)}
for folder in ['windows-http','windows-server','linux-http']:
 d=r/folder;j=json.loads((d/'summary.json').read_text());runs=j['records'];builds=j['builds']
 # windows-http includes an initial invalid Host server attempt; keep it, audit only completed client/resource subset.
 selected=[x for x in runs if x['scenario'] in ['http-success','http-timeout','http-peer-close','http-cancel','resources']] if folder=='windows-http' else runs
 selected_builds=[b for b in builds if b['case'].startswith(('http-','resources-'))] if folder=='windows-http' else builds
 for b in selected_builds:
  assert b['exit']==0 and b['status']=='success'
  if not b['case'].endswith('-plain'):
   identity=json.loads((d/(b['case']+'.identity.json')).read_text());assert identity['budget_policy']==identity['tools']['budget']=='23c-128x-64MiB-300s-1GiB-v1';assert 'http' in identity['runtime_link_inputs']['components'];assert j['materials']['http_sha256'] in json.dumps(identity['runtime_link_inputs']);assert b['cache_hit']==b['case'].endswith('-repeat')
   counts={p['pass']:sum(f['transformations'] for f in p['functions']) for p in identity['report']['passes']};assert counts['fla']>0
 for source in {b['case'].rsplit('-',1)[0] for b in selected_builds}:
  bycase={b['case']:b for b in selected_builds};assert bycase[source+'-fla']['exe_sha256']==bycase[source+'-repeat']['exe_sha256']
 for x in selected:
  assert x['status']=='success' and x['process_reaped'] and x['peer_thread_finished'] and not x['errors'];scenario=x['scenario'];code,err=expected[scenario];assert x['exit']==code
  if err:assert ('code='+err).encode().hex() in x['stderr_hex']
  else:assert x['stderr_hex']==''
  for file,key in [('.run.stdout.log','stdout_hex'),('.run.stderr.log','stderr_hex')]:assert (d/(x['case']+'-'+scenario+file)).read_bytes().hex()==x[key]
  value=(x['exit'],x['stdout_hex'],x['stderr_hex']);key=(folder,scenario)
  if x['case'].endswith('-plain'):goldens[key]=value
  else:assert goldens[key]==value
  if scenario.startswith('server'):assert x['peer']['eof'] and x['listener_closed_after_exit']
  if scenario in ['http-success','http-timeout','http-cancel']:assert x['peer']['eof']
 results.append(dict(folder=folder,selected_cli_builds=len(selected_builds),selected_actual_runs=len(selected),builds_success=True,semantic_mismatches=0,expected_error_runs=sum(expected[x['scenario']][1] is not None for x in selected)))
assert sum(v['selected_actual_runs'] for v in results)==48
initial=json.loads((r/'windows/summary.json').read_text());tls=next(b for b in initial['builds'] if b['case']=='https-plain');assert tls['exit']!=0 and tls['response']['error']['code']=='X06-RUNTIME-026' and tls['response']['error']['phase']=='build';assert all(tls[k] for k in ['old_preserved','no_new_ir','no_success_cache'])
linux_tls=json.loads((r/'linux-tls-blocker/summary.json').read_text());blocked=linux_tls['builds'][-1];assert blocked['case']=='https-plain' and blocked['exit']==2 and blocked['response']['error']['code']=='X06-RUNTIME-026' and blocked['response']['error']['phase']=='build' and all(blocked[k] for k in ['old_preserved','no_new_ir','no_success_cache']);assert not linux_tls['records'] and not linux_tls['complete']
internals=[]
for platform in ['windows','linux']:
 for name in ['b8_1_http_client','b8_2_http_server']:
  d=r/(platform+'-internal');j=json.loads((d/(name+'.command.json')).read_text());assert j['status']=='success' and j['exit']==0
  stdout=(d/(name+'.stdout.log')).read_text(encoding='utf-8');assert re.search(r'test result: ok\. 1 passed; 0 failed; 0 ignored;',stdout);assert ('test http::'+('client' if 'client' in name else 'server')+'::tests::'+name+' ... ') in stdout;internals.append(dict(platform=platform,test=name,exact_one_passed=True,obfuscated=False))
write=dict(passed=True,actual_cli_results=results,internal_supplement=internals,TLS_actual_CLI=dict(status='not_run',platforms=['Windows','WSL'],blocking_build='https-plain X06-RUNTIME-026/build missing crypto; protected old output',certificate_or_name_errors_observed=False),scope='public CLI compiled obfuscation HTTP/host cancel/closure and supplemental non-obfuscated internal tests only',release_authorized=False)
(r/'audit.json').write_text(json.dumps(write,indent=2)+'\n');print(json.dumps(results))
