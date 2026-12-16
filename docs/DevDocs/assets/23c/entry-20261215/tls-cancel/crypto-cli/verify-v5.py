"""Independent checks over 23C-TLS-PASSES v5 multi-pass TLS, close/drain and capability receipts."""
import hashlib,json,pathlib
P=pathlib.Path;r=P(__file__).resolve().parent;repo=r.parents[6]
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def load(name):return json.loads((r/name/'summary.json').read_text())
BASE=['tls-success','tls-untrusted','tls-cancel']
CLOSE=['tls-abrupt-after-response','tls-truncated-before-response','tls-close-notify-before-response','tls-fragmented-drain']
EXPECTED_PASSES={'fla':['fla'],'bcf':['bcf']}
CONTROL=b'0\n0\n1\n1\n'
SUCCESS_STDOUT=CONTROL+b'200\n6\n'+b''.join(str(v).encode()+b'\n' for v in b'secure')
result={}
for platform,folder in [('windows','windows-v5'),('linux','linux-v5')]:
 d=load(folder);v4=load(folder.replace('-v5','-v4'))
 assert d['execution_complete'] is True and d['complete'] is False
 blocked={b['variant']:b for b in d['blocked_variants']};assert set(blocked)=={'sub','fla-bcf-sub'}
 for variant,entry in blocked.items():
  assert entry['code']=='X11-CLI-OBF-007' and entry['phase']=='pass-budget-throttled' and entry['old_exe_preserved'] and entry['no_new_ir'] and entry['no_success_cache'],entry
 fixt=repo/'docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures'
 manifest=repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation'/('windows.json' if platform=='windows' else 'linux.json')
 assert d['materials']['manifest_sha256']==sha(manifest) and d['materials']['cert_sha256']==sha(fixt/'server.der') and d['materials']['root_sha256']==sha(fixt/'root.der')
 for key in ['core_sha256','runtime_sha256','http_sha256','manifest_sha256','cert_sha256','root_sha256']:assert d['materials'][key]==v4['materials'][key],(key,d['materials'][key],v4['materials'][key])
 assert d['materials']['source_sha256']==sha(r/folder/'https.xiao')==sha(r/folder.replace('-v5','-v4')/'https.xiao')
 builds={b['case']:b for b in d['builds']};expected_cases={'https-plain','https-fla','https-fla-repeat','https-bcf','https-bcf-repeat','https-sub','https-fla-bcf-sub'}
 assert set(builds)==expected_cases and len(d['builds'])==7
 plain=builds['https-plain'];assert plain['exit']==0 and plain['status']=='success' and plain.get('cache_hit') is None and plain.get('old_exe_replaced') is True
 pass_counts={}
 for variant in ['fla','bcf']:
  primary=builds['https-'+variant];repeat=builds['https-'+variant+'-repeat']
  assert primary['exit']==0 and primary['status']=='success' and primary['cache_hit'] is False
  assert repeat['exit']==0 and repeat['status']=='success' and repeat['cache_hit'] is True
  assert repeat['exe_sha256']==primary['exe_sha256'] and primary['exe_sha256']!=plain['exe_sha256']
  ident=json.loads((r/folder/('https-'+variant+'.identity.json')).read_text());rident=json.loads((r/folder/('https-'+variant+'-repeat.identity.json')).read_text());assert rident==ident
  assert ident['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1' and ident['core_sha256']==d['materials']['core_sha256']
  assert ident['config']=={'passes':EXPECTED_PASSES[variant],'schema_version':1,'seed':'1'}
  link=ident['runtime_link_inputs'];assert 'http' in link['components'] and d['materials']['http_sha256'] in json.dumps(link)
  archives={a['sha256'] for a in link['archives']};assert d['materials']['http_sha256'] in archives and d['materials']['runtime_sha256'] in archives
  counts={e['pass']:sum(f['transformations'] for f in e['functions']) for e in ident['report']['passes']}
  assert list(counts)==EXPECTED_PASSES[variant] and all(v>0 for v in counts.values()) and primary['pass_transformations']==counts
  pass_counts[variant]=counts
 for variant in ['sub','fla-bcf-sub']:
  row=builds['https-'+variant];assert row['exit']==2 and row['status']=='blocked' and row['error_code']=='X11-CLI-OBF-007' and row['error_phase']=='pass-budget-throttled' and row['old_exe_preserved'] and row['no_new_ir'] and row['no_success_cache'],row
  assert not (r/folder/('https-'+variant+'.identity.json')).exists()
 recs=d['records'];expected_keys=set()
 for variant in ['plain','fla','bcf']:
  for sc in BASE:expected_keys.add(('https-'+variant,sc,None))
  for sc in CLOSE:
   for it in range(2):expected_keys.add(('https-'+variant,sc,it))
 actual_keys=set((rec['case'],rec['scenario'],rec.get('iteration')) for rec in recs)
 assert actual_keys==expected_keys and len(recs)==33,(len(recs),actual_keys^expected_keys)
 for rec in recs:assert rec['status']=='success' and rec['errors']==[] and rec['process_reaped'] is True and rec['peer_thread_finished'] is True,rec
 by_sc={}
 for rec in recs:by_sc.setdefault(rec['scenario'],set()).add((rec['exit'],rec['stdout_hex'],rec['stderr_hex']))
 for sc in BASE+CLOSE:assert len(by_sc[sc])==1,(sc,by_sc[sc])
 for rec in recs:
  sc=rec['scenario'];stdout=bytes.fromhex(rec['stdout_hex']);stderr=bytes.fromhex(rec['stderr_hex'])
  if sc in ['tls-success','tls-fragmented-drain']:
   assert rec['exit']==0 and stderr==b'' and stdout==SUCCESS_STDOUT
   assert rec['observed_response_body_hex']=='736563757265'==rec['expected_response_body_hex']==rec['peer_response_body_hex'] and rec['response_body_exact'] is True
   assert rec['peer']['tls_version']=='TLSv1.3' and rec['peer']['alpn']=='http/1.1' and rec['peer']['response_body_hex']=='736563757265'
   if sc=='tls-success':assert rec['peer']['close_notify_exchange'] is True and rec['peer']['eof'] is True
   else:assert rec['peer']['fragments']==4 and rec['peer']['close_notify_sent'] is True and rec['peer']['eof'] is True
  elif sc=='tls-untrusted':
   assert rec['exit']==3 and 'code=HTTP_TLS_FAILED' in stderr.decode() and stdout==CONTROL and rec['peer'].get('tls_handshake_failed') and 'request_hex' not in rec['peer']
  elif sc=='tls-cancel':
   assert rec['exit']==2 and 'code=X09-DRIVER-001' in stderr.decode() and stdout==CONTROL and rec['peer'].get('request_hex') and rec['peer'].get('eof') is True
  elif sc=='tls-abrupt-after-response':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_TLS_FAILED' and 'code=HTTP_TLS_FAILED' in stderr.decode() and stdout==CONTROL
   assert rec['peer'].get('request_hex') and rec['peer'].get('abrupt_close') is True and rec['peer'].get('close_notify_sent') is False and rec['peer'].get('response_body_hex')=='736563757265'
  elif sc=='tls-truncated-before-response':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_TLS_FAILED' and 'code=HTTP_TLS_FAILED' in stderr.decode() and stdout==CONTROL
   assert rec['peer'].get('request_hex') and rec['peer'].get('abrupt_close') is True and rec['peer'].get('close_notify_sent') is False and rec['peer'].get('closed_without_response') is True and 'response_body_hex' not in rec['peer']
  elif sc=='tls-close-notify-before-response':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_PROTOCOL' and 'code=HTTP_PROTOCOL' in stderr.decode() and stdout==CONTROL
   assert rec['peer'].get('request_hex') and rec['peer'].get('close_notify_sent') is True and rec['peer'].get('response_sent') is False and 'response_body_hex' not in rec['peer']
 close_stats={}
 for sc in CLOSE:
  subset=[rec for rec in recs if rec['scenario']==sc];secs=[rec['seconds'] for rec in subset]
  close_stats[sc]=dict(exit=subset[0]['exit'],error_code=subset[0]['observed_error_code'],runs=len(subset),variants=sorted({rec['case'] for rec in subset}),stable=True,min_seconds=min(secs),max_seconds=max(secs))
 result[folder]=dict(complete=False,execution_complete=True,supported_variants=['plain','fla','bcf'],blocked_variants=['sub','fla-bcf-sub'],builds=7,records=33,semantic_comparison=True,body_exact='736563757265',pass_transformations=pass_counts,close_drain=close_stats,materials=d['materials'],materials_unchanged_vs_v4=True)
caps={}
for platform,folder in [('windows','windows-capabilities-v5'),('linux','linux-capabilities-v5')]:
 d=load(folder);assert d['complete'] is True and len(d['records'])==1
 rec=d['records'][0];assert rec['case']=='native-tls-denied-bcf' and rec['passes']==['bcf'] and rec['representative_new_pass']=='bcf'
 assert rec['exit']==2 and rec['response']['error']['code']=='X06-RUNTIME-026' and rec['status']=='rejected'
 assert rec['old_exe_preserved'] and rec['no_new_ir'] and rec['no_success_cache']
 tls=load('windows-v5' if platform=='windows' else 'linux-v5')
 assert (d['core_sha256'],d['runtime_sha256'],d['manifest_sha256'])==(tls['materials']['core_sha256'],tls['materials']['runtime_sha256'],tls['materials']['manifest_sha256'])
 caps[folder]=dict(complete=True,cli_calls=1,representative_pass='bcf',denial_code='X06-RUNTIME-026',preserves_exe_ir_cache=True)
result.update(caps)
out=r/'checks/v5-verification.json';out.write_text(json.dumps(result,indent=2)+'\n');print('verify-v5: OK',sorted(result))
