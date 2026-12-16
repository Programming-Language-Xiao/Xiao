"""Independent checks over 23C-TLS-PASSES v6 multi-pass TLS, close/drain and capability receipts."""
import hashlib,json,pathlib
P=pathlib.Path;r=P(__file__).resolve().parent;repo=r.parents[6]
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def load(name):return json.loads((r/name/'summary.json').read_text())
BASE=['tls-success','tls-untrusted','tls-cancel']
CLOSE=['tls-abrupt-after-response','tls-truncated-before-response','tls-close-notify-before-response','tls-fragmented-drain']
EXPECTED_PASSES={'fla':['fla'],'bcf':['bcf'],'sub':['sub'],'fla-bcf-sub':['sub','bcf','fla']}
CONTROL=b'0\n0\n1\n1\n'
SUCCESS_STDOUT=CONTROL+b'200\n6\n'+b''.join(str(v).encode()+b'\n' for v in b'secure')
result={}
for platform,folder in [('windows','windows-v6'),('linux','linux-v6')]:
 d=load(folder);v5=load(folder.replace('-v6','-v5'))
 assert d['execution_complete'] is True and d['complete'] is True and d['blocked_variants']==[],(folder,d.get('complete'),d.get('blocked_variants'))
 fixt=repo/'docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures'
 manifest=repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation'/('windows.json' if platform=='windows' else 'linux.json')
 assert d['materials']['manifest_sha256']==sha(manifest) and d['materials']['cert_sha256']==sha(fixt/'server.der') and d['materials']['root_sha256']==sha(fixt/'root.der')
 assert len(d['materials']['core_sha256'])==64 and d['materials']['core_sha256']!=v5['materials']['core_sha256']
 for key in ['runtime_sha256','http_sha256','manifest_sha256','cert_sha256','root_sha256','source_sha256']:assert d['materials'][key]==v5['materials'][key],(key,d['materials'][key],v5['materials'][key])
 assert d['materials']['source_sha256']==sha(r/folder/'https.xiao')==sha(r/folder.replace('-v6','-v5')/'https.xiao')
 builds={b['case']:b for b in d['builds']};expected_cases={'https-plain','https-fla','https-fla-repeat','https-bcf','https-bcf-repeat','https-sub','https-sub-repeat','https-fla-bcf-sub','https-fla-bcf-sub-repeat'}
 assert set(builds)==expected_cases and len(d['builds'])==9,(len(d['builds']),set(builds)^expected_cases)
 plain=builds['https-plain'];assert plain['exit']==0 and plain['status']=='success' and plain.get('cache_hit') is None and plain.get('old_exe_replaced') is True
 pass_counts={};exe_shas={plain['exe_sha256']};zero_records={}
 for variant in ['fla','bcf','sub','fla-bcf-sub']:
  primary=builds['https-'+variant];repeat=builds['https-'+variant+'-repeat']
  assert primary['exit']==0 and primary['status']=='success' and primary['cache_hit'] is False,primary
  assert repeat['exit']==0 and repeat['status']=='success' and repeat['cache_hit'] is True,repeat
  assert repeat['exe_sha256']==primary['exe_sha256'] and primary['exe_sha256'] not in exe_shas,(variant,primary['exe_sha256'])
  exe_shas.add(primary['exe_sha256'])
  ident=json.loads((r/folder/('https-'+variant+'.identity.json')).read_text());rident=json.loads((r/folder/('https-'+variant+'-repeat.identity.json')).read_text());assert rident==ident
  assert ident['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1' and ident['core_sha256']==d['materials']['core_sha256']
  assert ident['config']=={'passes':EXPECTED_PASSES[variant],'schema_version':1,'seed':'1'}
  link=ident['runtime_link_inputs'];assert 'http' in link['components'] and d['materials']['http_sha256'] in json.dumps(link)
  archives={a['sha256'] for a in link['archives']};assert d['materials']['http_sha256'] in archives and d['materials']['runtime_sha256'] in archives
  counts={e['pass']:sum(f['transformations'] for f in e['functions']) for e in ident['report']['passes']}
  assert list(counts)==EXPECTED_PASSES[variant] and all(v>0 for v in counts.values()) and primary['pass_transformations']==counts,counts
  assert all(v>0 for v in primary['changed_functions'].values()),primary['changed_functions']
  if 'sub' in counts:
   zero_by_pass={e['pass']:sum(1 for f in e['functions'] if f.get('eligible') is False and f['transformations']==0 and f.get('reason')=='no_eligible_sites' and f['changed'] is False) for e in ident['report']['passes']}
   assert primary['zero_candidate_records']==zero_by_pass, (variant, primary['zero_candidate_records'], zero_by_pass)
   assert zero_by_pass['sub']==23 and (variant=='sub' or zero_by_pass=={'sub':23,'bcf':1,'fla':0}), (variant, zero_by_pass)
   zero_records[variant]=zero_by_pass
  if variant=='fla-bcf-sub':
   fla_report=next(e for e in ident['report']['passes'] if e['pass']=='fla')
   too_many=[f for f in fla_report['functions'] if f.get('skipped')=='too many blocks']
   assert len(too_many)>=1 and all(f['transformations']==0 and f['changed'] is False for f in too_many),fla_report
  pass_counts[variant]=counts
 recs=d['records'];expected_keys=set()
 for variant in ['plain','fla','bcf','sub','fla-bcf-sub']:
  for sc in BASE:expected_keys.add(('https-'+variant,sc,None))
  for sc in CLOSE:
   for it in range(2):expected_keys.add(('https-'+variant,sc,it))
 actual_keys=set((rec['case'],rec['scenario'],rec.get('iteration')) for rec in recs)
 assert actual_keys==expected_keys and len(recs)==55,(len(recs),actual_keys^expected_keys)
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
  assert len(subset)==10 and sorted({rec['case'] for rec in subset})==sorted(['https-'+v for v in ['plain','fla','bcf','sub','fla-bcf-sub']]),sc
  close_stats[sc]=dict(exit=subset[0]['exit'],error_code=subset[0]['observed_error_code'],runs=len(subset),variants=sorted({rec['case'] for rec in subset}),stable=True,min_seconds=min(secs),max_seconds=max(secs))
 result[folder]=dict(complete=True,execution_complete=True,supported_variants=['plain','fla','bcf','sub','fla-bcf-sub'],blocked_variants=[],builds=9,records=55,semantic_comparison=True,body_exact='736563757265',pass_transformations=pass_counts,zero_candidate_records=zero_records,close_drain=close_stats,materials=d['materials'],runtime_materials_unchanged_vs_v5=True,core_changed_vs_v5=True)
caps={}
for platform,folder in [('windows','windows-capabilities-v6'),('linux','linux-capabilities-v6')]:
 d=load(folder);assert d['complete'] is True and len(d['records'])==2,(folder,d.get('complete'),len(d.get('records',[])))
 rows={rec['case']:rec for rec in d['records']};assert set(rows)=={'native-tls-denied-sub','native-tls-denied-fla-bcf-sub'}
 for name,rec in rows.items():
  assert rec['exit']==2 and rec['response']['error']['code']=='X06-RUNTIME-026' and rec['status']=='rejected',rec
  assert rec['old_exe_preserved'] and rec['no_new_ir'] and rec['no_success_cache'] and rec['no_new_ir_absent'],rec
 assert rows['native-tls-denied-sub']['passes']==['sub'] and rows['native-tls-denied-fla-bcf-sub']['passes']==['fla','bcf','sub']
 tls=load('windows-v6' if platform=='windows' else 'linux-v6')
 assert (d['core_sha256'],d['runtime_sha256'],d['manifest_sha256'])==(tls['materials']['core_sha256'],tls['materials']['runtime_sha256'],tls['materials']['manifest_sha256'])
 caps[folder]=dict(complete=True,cli_calls=2,cases=['sub','fla-bcf-sub'],denial_code='X06-RUNTIME-026',preserves_exe_ir_cache=True)
result.update(caps)
out=r/'checks/v6-verification.json';out.write_text(json.dumps(result,indent=2)+'\n');print('verify-v6: OK',sorted(result))
