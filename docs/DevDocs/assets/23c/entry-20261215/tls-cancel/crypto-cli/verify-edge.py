"""Independent checks over 23C-TLS-EDGE wrong-SAN, close/drain concurrency/stress and capability receipts."""
import hashlib,json,pathlib
P=pathlib.Path;r=P(__file__).resolve().parent;repo=r.parents[6]
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def load(folder):return json.loads((r/'edge-v1'/folder/'summary.json').read_text(encoding='utf-8'))
BASE=['tls-success','tls-untrusted','tls-wrong-san']
CLOSE=['tls-abrupt-after-response','tls-truncated-before-response','tls-close-notify-before-response','tls-fragmented-drain','tls-handshake-early-close','tls-partial-record-close','tls-slow-fragmented-cancel','tls-half-close-after-response']
NOVEL=['tls-handshake-early-close','tls-partial-record-close','tls-half-close-after-response']
REPEATS={'plain':3,'fla':2,'fla-bcf-sub':3}
EXPECTED_PASSES={'fla':['fla'],'fla-bcf-sub':['sub','bcf','fla']}
EXPECTED_EXIT={'tls-success':0,'tls-untrusted':3,'tls-wrong-san':3,'tls-abrupt-after-response':3,'tls-truncated-before-response':3,'tls-close-notify-before-response':3,'tls-fragmented-drain':0,'tls-slow-fragmented-cancel':2}
EXPECTED_CODE={'tls-untrusted':'HTTP_TLS_FAILED','tls-wrong-san':'HTTP_TLS_FAILED','tls-abrupt-after-response':'HTTP_TLS_FAILED','tls-truncated-before-response':'HTTP_TLS_FAILED','tls-close-notify-before-response':'HTTP_PROTOCOL','tls-slow-fragmented-cancel':'X09-DRIVER-001'}
CONCURRENT=[('concurrent-fragmented-drain','tls-fragmented-drain'),('concurrent-slow-cancel','tls-slow-fragmented-cancel'),('concurrent-abrupt-close','tls-abrupt-after-response')]
CONTROL=b'0\n0\n1\n1\n'
SUCCESS_STDOUT=CONTROL+b'200\n6\n'+b''.join(str(v).encode()+b'\n' for v in b'secure')
result={}
fixtures=repo/'docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures'
fb=json.loads((r/'edge-v1'/'fixture-build.json').read_text(encoding='utf-8'))
manifest_files={'windows':repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json','linux':repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json'}
assert fb['production_manifests']['windows_sha256']==sha(manifest_files['windows']) and fb['production_manifests']['linux_sha256']==sha(manifest_files['linux']) and fb['production_manifests']['unchanged'] is True
assert fb['source']['sha256']==sha(repo/'core/rust/crates/xiao-runtime-http/src/http/fixture.rs') and fb['source']['diff_only_file']=='core/rust/crates/xiao-runtime-http/src/http/fixture.rs'
for platform,folder,archive in [('windows','windows','fixture-windows'),('linux','linux','fixture-linux')]:
 d=load(folder);v6=json.loads((r/('windows-v6' if platform=='windows' else 'linux-v6')/'summary.json').read_text(encoding='utf-8'))
 assert d['execution_complete'] is True and d['complete'] is True and d['capabilities_complete'] is True and d['blocked_variants']==[],(folder,d.get('complete'),d.get('capabilities_complete'),d.get('blocked_variants'))
 manifest=repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation'/('windows.json' if platform=='windows' else 'linux.json')
 assert d['materials']['manifest_sha256']==sha(manifest)==v6['materials']['manifest_sha256']
 assert d['materials']['cert_sha256']==sha(fixtures/'server.der') and d['materials']['root_sha256']==sha(fixtures/'root.der')
 assert d['materials']['core_sha256']==v6['materials']['core_sha256'],('core changed unexpectedly',platform)
 assert d['materials']['source_sha256']==sha(r/'edge-v1'/folder/'https.xiao')==v6['materials']['source_sha256']
 fa=json.loads((r/'edge-v1'/archive/'archives.json').read_text(encoding='utf-8'))
 assert fa['target']==('x86_64-pc-windows-msvc' if platform=='windows' else 'x86_64-unknown-linux-gnu')
 pfb=fb['platforms'][platform]
 assert pfb['target']==fa['target'] and pfb['features']==fa['features'] and pfb['core_features']==fa['core_features']
 assert pfb['old']['runtime_sha256']==v6['materials']['runtime_sha256'] and pfb['old']['http_sha256']==v6['materials']['http_sha256']
 assert pfb['new']['runtime_sha256']==fa['core']['sha256'] and pfb['new']['http_sha256']==fa['http']['sha256']
 assert sha(r/'edge-v1'/archive/'fixture-source.diff')==fb['source']['diff_sha256']
 assert fa['features']==['b8-evidence'] and fa['core_features']==['tls-test-support'] and fa['core_abi_count']==279 and len(fa['http_abi'])==19 and fa['core_http_symbols']==0 and fa['duplicate_abi_symbols']==0
 assert d['materials']['runtime_sha256']==fa['core']['sha256'] and d['materials']['http_sha256']==fa['http']['sha256']
 assert d['materials']['http_sha256']!=v6['materials']['http_sha256'],('new fixture HTTP sha equals old',platform)
 assert d['materials']['source_sha256']==sha(r/'edge-v1'/folder/'https.xiao')
 builds={b['case']:b for b in d['builds']};expected_cases={'https-plain','https-fla','https-fla-repeat','https-fla-bcf-sub','https-fla-bcf-sub-repeat'}
 assert set(builds)==expected_cases and len(d['builds'])==5,(platform,len(d['builds']),set(builds)^expected_cases)
 plain=builds['https-plain'];assert plain['exit']==0 and plain['status']=='success' and plain.get('cache_hit') is None and plain.get('old_exe_replaced') is True
 pass_counts={};exe_shas={plain['exe_sha256']};zero_records={}
 for variant in ['fla','fla-bcf-sub']:
  primary=builds['https-'+variant];repeat=builds['https-'+variant+'-repeat']
  assert primary['exit']==0 and primary['status']=='success' and primary['cache_hit'] is False,primary
  assert repeat['exit']==0 and repeat['status']=='success' and repeat['cache_hit'] is True,repeat
  assert repeat['exe_sha256']==primary['exe_sha256'] and primary['exe_sha256'] not in exe_shas,(variant,primary['exe_sha256'])
  exe_shas.add(primary['exe_sha256'])
  ident=json.loads((r/'edge-v1'/folder/('https-'+variant+'.identity.json')).read_text(encoding='utf-8'))
  rident=json.loads((r/'edge-v1'/folder/('https-'+variant+'-repeat.identity.json')).read_text(encoding='utf-8'));assert rident==ident
  assert ident['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1' and ident['core_sha256']==d['materials']['core_sha256']
  assert ident['config']=={'passes':EXPECTED_PASSES[variant],'schema_version':1,'seed':'1'}
  link=ident['runtime_link_inputs'];assert 'http' in link['components'] and d['materials']['http_sha256'] in json.dumps(link)
  archives={a['sha256'] for a in link['archives']};assert d['materials']['http_sha256'] in archives and d['materials']['runtime_sha256'] in archives
  counts={e['pass']:sum(f['transformations'] for f in e['functions']) for e in ident['report']['passes']}
  assert list(counts)==EXPECTED_PASSES[variant] and all(v>0 for v in counts.values()) and primary['pass_transformations']==counts,counts
  assert all(v>0 for v in primary['changed_functions'].values()),primary['changed_functions']
  if 'sub' in counts:
   zero_by_pass={e['pass']:sum(1 for f in e['functions'] if f.get('eligible') is False and f['transformations']==0 and f.get('reason')=='no_eligible_sites' and f['changed'] is False) for e in ident['report']['passes']}
   assert primary['zero_candidate_records']==zero_by_pass and zero_by_pass['sub']==23,(variant,primary['zero_candidate_records'],zero_by_pass)
   zero_records[variant]=zero_by_pass
  if variant=='fla-bcf-sub':
   fla_report=next(e for e in ident['report']['passes'] if e['pass']=='fla');too_many=[f for f in fla_report['functions'] if f.get('skipped')=='too many blocks']
   assert len(too_many)>=1 and all(f['transformations']==0 and f['changed'] is False for f in too_many)
  pass_counts[variant]=counts
 recs=d['records'];expected_keys=set()
 for variant in ['plain','fla','fla-bcf-sub']:
  for sc in BASE:expected_keys.add(('https-'+variant,sc,None,None,None))
  for sc in CLOSE:
   for it in range(REPEATS[variant]):expected_keys.add(('https-'+variant,sc,it,None,None))
 for group,sc in CONCURRENT:
  for idx,label in enumerate(['https-plain','https-fla','https-fla-bcf-sub','https-plain']):expected_keys.add((label,sc,0,group,idx))
 actual_keys=set((rec['case'],rec['scenario'],rec.get('iteration'),rec.get('concurrency_group'),rec.get('concurrency_member')) for rec in recs)
 assert actual_keys==expected_keys and len(recs)==85,(platform,len(recs),actual_keys^expected_keys)
 for rec in recs:
  assert rec['status']=='success' and rec['errors']==[] and rec['process_reaped'] is True and rec['peer_thread_finished'] is True and rec.get('seconds',99)<15,rec
  assert not rec['peer'].get('errors'),rec
 by_sc={}
 for rec in recs:by_sc.setdefault(rec['scenario'],set()).add((rec['exit'],rec['stdout_hex'],rec['stderr_hex']))
 for sc in BASE+CLOSE:assert len(by_sc[sc])==1,(platform,sc,by_sc[sc])
 for rec in recs:
  sc=rec['scenario'];stdout=bytes.fromhex(rec['stdout_hex']);stderr=bytes.fromhex(rec['stderr_hex']);peer=rec['peer']
  if sc in ['tls-success','tls-fragmented-drain']:
   assert rec['exit']==0 and stderr==b'' and stdout==SUCCESS_STDOUT
   assert rec['observed_response_body_hex']=='736563757265'==rec['expected_response_body_hex']==rec['peer_response_body_hex'] and rec['response_body_exact'] is True
   assert peer['tls_version']=='TLSv1.3' and peer['alpn']=='http/1.1' and peer['response_body_hex']=='736563757265'
   if sc=='tls-success':assert peer['close_notify_exchange'] is True and peer['eof'] is True
   else:assert peer['fragments']==4 and peer['close_notify_sent'] is True and peer['eof'] is True and peer['response_sent'] is True
  elif sc=='tls-untrusted':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_TLS_FAILED' and 'code=HTTP_TLS_FAILED' in stderr.decode() and stdout==CONTROL
   assert peer.get('tls_handshake_failed') is True and 'request_hex' not in peer and peer.get('trusted_leaf_used') is False and peer.get('untrusted_self_signed_matching_name') is True
  elif sc=='tls-wrong-san':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_TLS_FAILED' and 'code=HTTP_TLS_FAILED' in stderr.decode() and stdout==CONTROL
   assert rec.get('tls_host_alias_env')=='wrong.xiao.test' and rec.get('url_host')=='wrong.xiao.test'
   assert peer.get('tls_handshake_failed') is True and 'request_hex' not in peer and peer.get('trusted_leaf_used') is True and peer.get('certificate_dns_mismatch') is True and peer.get('expected_server_dns_name')=='server.xiao.test' and peer.get('requested_host')=='wrong.xiao.test'
  elif sc=='tls-abrupt-after-response':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_TLS_FAILED' and 'code=HTTP_TLS_FAILED' in stderr.decode() and stdout==CONTROL
   assert peer.get('request_hex') and peer.get('abrupt_close') is True and peer.get('close_notify_sent') is False and peer.get('response_body_hex')=='736563757265'
  elif sc=='tls-truncated-before-response':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_TLS_FAILED' and 'code=HTTP_TLS_FAILED' in stderr.decode() and stdout==CONTROL
   assert peer.get('request_hex') and peer.get('abrupt_close') is True and peer.get('close_notify_sent') is False and peer.get('closed_without_response') is True and 'response_body_hex' not in peer
  elif sc=='tls-close-notify-before-response':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_PROTOCOL' and 'code=HTTP_PROTOCOL' in stderr.decode() and stdout==CONTROL
   assert peer.get('request_hex') and peer.get('close_notify_sent') is True and peer.get('response_sent') is False and 'response_body_hex' not in peer
  elif sc=='tls-slow-fragmented-cancel':
   assert rec['exit']==2 and rec['observed_error_code']=='X09-DRIVER-001' and 'code=X09-DRIVER-001' in stderr.decode() and stdout==CONTROL
   assert peer.get('request_hex') and peer.get('eof') is True and peer.get('tls_version')=='TLSv1.3' and peer.get('alpn')=='http/1.1' and peer.get('cancel_file_written') is True and peer.get('fragments_before_cancel')==1 and peer.get('fragments_sent',0)>=1
  elif sc=='tls-handshake-early-close':
   assert rec['differential_only'] is True and rec['expected_runtime_exit'] is None and rec['expected_error_code'] is None
   assert peer.get('closed_during_handshake') is True and peer.get('handshake_closed_early') is True and 'request_hex' not in peer
   assert rec['exit']==3 and rec['observed_error_code'] not in (None,'HTTP_TIMEOUT') and ('code='+rec['observed_error_code']) in stderr.decode() and stdout==CONTROL,rec
  elif sc=='tls-partial-record-close':
   assert rec['differential_only'] is True and rec['expected_runtime_exit'] is None and rec['expected_error_code'] is None
   assert peer.get('request_hex') and peer.get('partial_record_truncated') is True and peer.get('partial_record_bytes_sent',0)>0 and peer.get('close_notify_sent') is False
   assert rec['exit']==3 and rec['observed_error_code'] not in (None,'HTTP_TIMEOUT') and ('code='+rec['observed_error_code']) in stderr.decode() and stdout==CONTROL,rec
  elif sc=='tls-half-close-after-response':
   assert rec['differential_only'] is True and rec['expected_runtime_exit'] is None and rec['expected_error_code'] is None
   assert peer.get('request_hex') and peer.get('tcp_write_half_closed') is True and peer.get('close_notify_sent') is False and peer.get('response_body_hex')=='736563757265'
   assert (rec['exit']==0 and stderr==b'' and stdout==SUCCESS_STDOUT) or (rec['exit']==3 and rec['observed_error_code'] not in (None,'HTTP_TIMEOUT') and ('code='+rec['observed_error_code']) in stderr.decode() and stdout==CONTROL),rec
 wrong={}
 for variant in ['plain','fla','fla-bcf-sub']:
  label='https-'+variant;w=next(rec for rec in recs if rec['case']==label and rec['scenario']=='tls-wrong-san');u=next(rec for rec in recs if rec['case']==label and rec['scenario']=='tls-untrusted')
  wrong[variant]=dict(wrong_san=dict(exit=w['exit'],error_code=w['observed_error_code'],peer_tls_error=w['peer'].get('tls_error')),untrusted=dict(exit=u['exit'],error_code=u['observed_error_code'],peer_tls_error=u['peer'].get('tls_error')),public_diagnostic_identical=((w['exit'],w['stdout_hex'],w['stderr_hex'])==(u['exit'],u['stdout_hex'],u['stderr_hex'])),peer_error_identical=(w['peer'].get('tls_error')==u['peer'].get('tls_error')))
 close_stats={}
 for sc in CLOSE:
  subset=[rec for rec in recs if rec['scenario']==sc];secs=[rec['seconds'] for rec in subset]
  close_stats[sc]=dict(exit=subset[0]['exit'],error_code=subset[0]['observed_error_code'],differential_only=subset[0].get('differential_only',False),runs=len(subset),variants=sorted({rec['case'] for rec in subset}),concurrency_runs=len([rec for rec in subset if rec.get('concurrency_group')]),stable=True,min_seconds=min(secs),max_seconds=max(secs))
 conc={}
 for group,sc in CONCURRENT:
  subset=[rec for rec in recs if rec.get('concurrency_group')==group]
  assert len(subset)==4 and [rec['concurrency_member'] for rec in subset]==[0,1,2,3] and [rec['case'] for rec in subset]==['https-plain','https-fla','https-fla-bcf-sub','https-plain'],(group,[(rec.get('concurrency_member'),rec['case']) for rec in subset])
  assert all(rec['concurrency_size']==4 and rec['scenario']==sc for rec in subset)
  conc[group]=dict(scenario=sc,members=[rec['case'] for rec in subset],runs=4,all_reaped=True,all_peer_threads_finished=True,max_seconds=max(rec['seconds'] for rec in subset),matches_single_connection=True)
 caps=d['capabilities'];assert d['capabilities_complete'] is True and len(caps)==2,(platform,len(caps))
 caprows={row['case']:row for row in caps};assert set(caprows)=={'native-tls-denied-plain','native-tls-denied-fla-bcf-sub'}
 assert caprows['native-tls-denied-plain']['passes']==[] and caprows['native-tls-denied-fla-bcf-sub']['passes']==['fla','bcf','sub']
 for row in caps:
  assert row['exit']==2 and row['response']['error']['code']=='X06-RUNTIME-026' and row['status']=='rejected',row
  assert row['old_exe_preserved'] and row['no_new_ir'] and row['no_success_cache'] and row['no_new_ir_absent'] and '--allow-crypto' not in row['argv'],row
 result[folder]=dict(complete=True,execution_complete=True,supported_variants=['plain','fla','fla-bcf-sub'],blocked_variants=[],builds=5,records=85,base_scenarios=BASE,close_drain=close_stats,concurrency=conc,wrong_san=wrong,pass_transformations=pass_counts,zero_candidate_records=zero_records,capabilities=dict(cli_calls=2,cases=['plain','fla-bcf-sub'],denial_code='X06-RUNTIME-026'),materials=d['materials'],fixture=dict(old_http_sha256=v6['materials']['http_sha256'],new_http_sha256=d['materials']['http_sha256'],old_runtime_sha256=v6['materials']['runtime_sha256'],new_runtime_sha256=d['materials']['runtime_sha256'],http_changed=True,runtime_changed=(d['materials']['runtime_sha256']!=v6['materials']['runtime_sha256'])))
out=r/'checks'/'edge-verification.json';out.write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8');print('verify-edge: OK',sorted(result))
