"""Independent checks over 23C-MACOS-TLS receipts produced by probe-macos-tls.py."""
import argparse,collections,hashlib,json,pathlib
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def plugin_path():return P(__file__).resolve().parent
def find_repo():
 for candidate in [plugin_path(),*plugin_path().parents]:
  if (candidate/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json').is_file():return candidate
 raise SystemExit('cannot locate repository root from '+str(__file__))
CONTROL='def choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nfor marker in [0, 0, 1, 1]\n    print(choose(marker > 0))\n'
SOURCE='import std.http as http\nfrom std.args import argv\n\n'+CONTROL+'\nclient = http.client_open()\ntry\n    response = http.request_tls(client, "GET", argv()[0], [], [], 1000)\n    try\n        body = http.response_body(response)\n        print(http.response_status(response))\n        print(len(body))\n        for value in body\n            print(value)\n    finally\n        http.response_close(response)\nfinally\n    http.client_close(client)\n'
EXPECTED_BODY=b'secure'
CONTROL_STDOUT=b'0\n0\n1\n1\n'
SUCCESS_STDOUT=CONTROL_STDOUT+b'200\n6\n'+b''.join(str(v).encode()+b'\n' for v in EXPECTED_BODY)
BASE=['tls-success','tls-untrusted','tls-cancel']
CLOSE=['tls-abrupt-after-response','tls-truncated-before-response','tls-close-notify-before-response','tls-fragmented-drain']
VARIANT_NAMES=['plain','fla','bcf','sub','fla-bcf-sub']
EXPECTED_PASSES={'fla':['fla'],'bcf':['bcf'],'sub':['sub'],'fla-bcf-sub':['sub','bcf','fla']}
CAP_CASES={'native-tls-denied-sub':['sub'],'native-tls-denied-fla-bcf-sub':['fla','bcf','sub']}
IMMUTABLE_MANIFEST_KEYS=['schema_version','llvm','host','source_commit','source_tree','source_manifest_sha256','patches','abi','manifest_variant','parameters_version','applied_content_tree_sha256']
MAX_FILE_BYTES=1024*1024
def error_code(stderr):
 import re
 m=re.search(rb'code=([A-Z0-9_-]+)',stderr)
 return m.group(1).decode() if m else None
def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--receipt',required=True,help='Imported or CI receipt root containing probe/ and setup/')
 p.add_argument('--repo',help='Repository root; defaults to discovery from this script')
 p.add_argument('--manifest',help='Compiled macOS manifest; defaults to <receipt>/setup/compiled-macos-manifest.json')
 p.add_argument('--fixture-archives',help='Fixture archives.json; defaults to <receipt>/setup/fixture-archives.json')
 p.add_argument('--output',help='Optional path for the verification JSON record')
 a=p.parse_args();receipt=P(a.receipt).resolve();repo=P(a.repo).resolve() if a.repo else find_repo()
 probe=receipt/'probe';summary_path=probe/'summary.json';assert summary_path.is_file(),('missing probe summary',str(summary_path))
 d=json.loads(summary_path.read_text(encoding='utf-8'))
 assert d['execution_complete'] is True and d['complete'] is True and d['capabilities_complete'] is True and d['blocked_variants']==[],(d.get('complete'),d.get('blocked_variants'))
 assert d['release_authorized'] is False and 'loopback' in d['network'].lower()
 plat=d['platform'];assert plat['os']=='macos' and plat['machine']=='arm64' and plat.get('tls13') is True and plat.get('python_ssl') and plat.get('openssl'),plat
 # Independent probe boundedness and receipt-safety checks (finalize bounds setup logs too).
 probe_files=sorted(p for p in probe.rglob('*') if p.is_file())
 for path in probe_files:
  rel=path.relative_to(receipt).as_posix();assert not any(token in path.name for token in ['server-key','untrusted-key']) and path.suffix!='.pk8',('private key file in receipt',rel)
  assert path.stat().st_size<=MAX_FILE_BYTES,('probe file exceeds 1MiB',rel,path.stat().st_size)
  assert b'PRIVATE KEY-----' not in path.read_bytes(),('private key material in receipt',rel)
 for path in sorted(p for p in receipt.rglob('*') if p.is_file() and p not in probe_files):
  rel=path.relative_to(receipt).as_posix();assert not any(token in path.name for token in ['server-key','untrusted-key']) and path.suffix!='.pk8',('private key file in receipt',rel)
  with path.open('rb') as handle:head=handle.read(2*MAX_FILE_BYTES)
  assert b'PRIVATE KEY-----' not in head,('private key material in receipt',rel)
  if path.suffix=='.json' or rel in ['ci.json','verification.json','index.json','omitted.json']:
   assert path.stat().st_size<=MAX_FILE_BYTES,('JSON file exceeds 1MiB',rel,path.stat().st_size)
 manifest_path=P(a.manifest).resolve() if a.manifest else receipt/'setup'/'compiled-macos-manifest.json';assert manifest_path.is_file(),('missing compiled manifest',str(manifest_path))
 template_path=repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json';assert template_path.is_file()
 mf=json.loads(manifest_path.read_text(encoding='utf-8'));template=json.loads(template_path.read_text(encoding='utf-8'))
 assert d['materials']['manifest_sha256']==sha(manifest_path),'manifest digest mismatch'
 assert mf.get('build_state')=='ready' and mf.get('manifest_variant')=='23b-observer-v1' and mf.get('parameters_version')==1
 for key in IMMUTABLE_MANIFEST_KEYS:assert mf.get(key)==template.get(key),(key,mf.get(key),template.get(key))
 roles={entry['role'] for entry in mf['files']};assert {'plugin','linker','clang','llvm-as','llc','opt','formula-closure'}.issubset(roles),roles
 assert isinstance(mf.get('http_link_inputs'),list) and isinstance(mf.get('link_directories'),list)
 for entry in mf['files']:assert len(entry['sha256'])==64 and entry['path'],entry
 fixture_path=P(a.fixture_archives).resolve() if a.fixture_archives else receipt/'setup'/'fixture-archives.json';assert fixture_path.is_file(),('missing fixture archives',str(fixture_path))
 fa=json.loads(fixture_path.read_text(encoding='utf-8'))
 assert fa['target']=='aarch64-apple-darwin' and fa['features']==['b8-evidence'] and fa['core_features']==['tls-test-support'],fa
 assert fa['core']['sha256']==d['materials']['runtime_sha256'] and fa['http']['sha256']==d['materials']['http_sha256']
 assert fa['core']['bytes']>0 and fa['http']['bytes']>0 and fa['core_members']>0 and fa['http_members']>0 and fa['core_abi_count']>0
 assert len(fa['http_abi'])==19 and fa['core_http_symbols']==0 and fa['duplicate_abi_symbols']==0,fa
 assert fa['core']['path'].endswith('/libxiao_runtime.a') and fa['http']['path'].endswith('/http/libxiao_runtime_http.a'),(fa['core']['path'],fa['http']['path'])
 for key in ['core_sha256','runtime_sha256','http_sha256','manifest_sha256','cert_sha256','root_sha256','source_sha256']:
  assert isinstance(d['materials'][key],str) and len(d['materials'][key])==64,(key,d['materials'][key])
 assert d['materials']['runtime_sha256']!=d['materials']['http_sha256']
 fixt=repo/'docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures'
 assert d['materials']['cert_sha256']==sha(fixt/'server.der') and d['materials']['root_sha256']==sha(fixt/'root.der')
 assert (probe/'https.xiao').read_bytes()==SOURCE.encode(),'https.xiao source differs from frozen probe source'
 assert d['materials']['source_sha256']==sha(probe/'https.xiao')
 peer=json.loads((probe/'tls-peer-config.json').read_text(encoding='utf-8'))
 assert peer['tls']=='TLSv1.3 only' and peer['alpn']=='http/1.1'
 assert peer['trusted_server_der_sha256']==d['materials']['cert_sha256']
 untrusted=probe/'untrusted-public.pem';assert untrusted.is_file() and sha(untrusted)==peer['untrusted_cert_pem_sha256']
 assert b'CERTIFICATE' in untrusted.read_bytes() and b'PRIVATE KEY' not in untrusted.read_bytes()
 assert peer['close_drain']['scenarios']==CLOSE and peer['close_drain']['repeats']==2
 assert 'temporary' in peer['private_keys'].lower()
 builds={b['case']:b for b in d['builds']};expected_cases={'https-plain','https-fla','https-fla-repeat','https-bcf','https-bcf-repeat','https-sub','https-sub-repeat','https-fla-bcf-sub','https-fla-bcf-sub-repeat'}
 assert set(builds)==expected_cases and len(d['builds'])==9,(len(d['builds']),set(builds)^expected_cases)
 plain=builds['https-plain'];assert plain['exit']==0 and plain['status']=='success' and plain.get('cache_hit') is None and plain.get('old_exe_replaced') is True
 assert json.loads((probe/'https-plain.stdout.log').read_text(encoding='utf-8'))==plain['response']
 for case in ['https-plain','https-fla','https-fla-repeat','https-bcf','https-bcf-repeat','https-sub','https-sub-repeat','https-fla-bcf-sub','https-fla-bcf-sub-repeat']:
  assert (probe/(case+'.stdout.log')).is_file() and (probe/(case+'.stderr.log')).is_file(),case
 pass_counts={};exe_shas={plain['exe_sha256']};zero_records={};flatten_skips={}
 manifest_roles=collections.Counter((entry['role'],entry['sha256']) for entry in mf['files'])
 for variant in ['fla','bcf','sub','fla-bcf-sub']:
  primary=builds['https-'+variant];repeat=builds['https-'+variant+'-repeat']
  assert primary['exit']==0 and primary['status']=='success' and primary['cache_hit'] is False,primary
  assert repeat['exit']==0 and repeat['status']=='success' and repeat['cache_hit'] is True,repeat
  assert repeat['exe_sha256']==primary['exe_sha256'] and primary['exe_sha256'] not in exe_shas,(variant,primary['exe_sha256'])
  assert repeat.get('cache_entries_before')==repeat.get('cache_entries_after') and repeat.get('cache_entries_before',0)>0,repeat
  exe_shas.add(primary['exe_sha256'])
  assert json.loads((probe/('https-'+variant+'.stdout.log')).read_text(encoding='utf-8'))==primary['response']
  assert json.loads((probe/('https-'+variant+'-repeat.stdout.log')).read_text(encoding='utf-8'))==repeat['response']
  assert json.loads(primary['response']['value']['value'])['cache_hit'] is False
  assert json.loads(repeat['response']['value']['value'])['cache_hit'] is True
  ident=json.loads((probe/('https-'+variant+'.identity.json')).read_text(encoding='utf-8'));rident=json.loads((probe/('https-'+variant+'-repeat.identity.json')).read_text(encoding='utf-8'));assert rident==ident
  assert ident['domain']=='xiao.obfuscation.v1' and ident['target'].startswith('triple=aarch64-apple-darwin;'),ident.get('target')
  assert ident['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1' and ident['tools']['budget']=='23c-128x-64MiB-300s-1GiB-v1'
  assert ident['core_sha256']==d['materials']['core_sha256']
  assert ident['config']=={'passes':EXPECTED_PASSES[variant],'schema_version':1,'seed':'1'},ident['config']
  assert collections.Counter((entry['role'],entry['sha256']) for entry in ident['tools']['files'])==manifest_roles
  link=ident['runtime_link_inputs'];assert 'http' in link['components'] and d['materials']['http_sha256'] in json.dumps(link)
  archives={item['sha256'] for item in link['archives']};assert d['materials']['http_sha256'] in archives and d['materials']['runtime_sha256'] in archives
  assert len(link['http_inputs'])==len(mf['http_link_inputs']),(len(link['http_inputs']),mf['http_link_inputs'])
  for entry in link['http_inputs']:assert len(entry['sha256'])==64,entry
  counts={entry['pass']:sum(f['transformations'] for f in entry['functions']) for entry in ident['report']['passes']}
  assert list(counts)==EXPECTED_PASSES[variant] and all(v>0 for v in counts.values()) and primary['pass_transformations']==counts,counts
  changed={entry['pass']:len(entry['changed_functions']) for entry in ident['report']['passes']}
  assert all(v>0 for v in changed.values()) and primary['changed_functions']==changed,(primary['changed_functions'],changed)
  zero_by_pass={entry['pass']:sum(1 for f in entry['functions'] if f.get('eligible') is False and f['transformations']==0 and f.get('reason')=='no_eligible_sites' and f.get('changed') is False) for entry in ident['report']['passes']}
  assert primary['zero_candidate_records']==zero_by_pass,(variant,primary['zero_candidate_records'],zero_by_pass)
  if 'sub' in counts:assert zero_by_pass['sub']>=1,(variant,zero_by_pass)
  if variant=='fla-bcf-sub':
   fla_report=next(entry for entry in ident['report']['passes'] if entry['pass']=='fla')
   skipped=[f for f in fla_report['functions'] if f.get('skipped')]
   assert all(f['skipped'] in ['too few blocks','too many blocks'] and f['transformations']==0 and f['changed'] is False for f in skipped),fla_report
   flatten_skips['fla-bcf-sub']={reason:sum(1 for f in skipped if f['skipped']==reason) for reason in sorted({f['skipped'] for f in skipped})}
  pass_counts[variant]=counts;zero_records[variant]=zero_by_pass
 recs=d['records'];expected_keys=set()
 for variant in VARIANT_NAMES:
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
  run_tag=rec['case']+'-'+rec['scenario']+(('-r'+str(rec['iteration'])) if rec.get('iteration') is not None else '')
  stdout_bytes=bytes.fromhex(rec['stdout_hex']);stderr_bytes=bytes.fromhex(rec['stderr_hex'])
  assert (probe/(run_tag+'.run.stdout.log')).read_bytes()==stdout_bytes,run_tag
  assert (probe/(run_tag+'.run.stderr.log')).read_bytes()==stderr_bytes,run_tag
  assert rec['observed_error_code']==error_code(stderr_bytes),run_tag
  sc=rec['scenario']
  if sc in ['tls-success','tls-fragmented-drain']:
   assert rec['exit']==0 and stderr_bytes==b'' and stdout_bytes==SUCCESS_STDOUT
   assert rec['observed_response_body_hex']=='736563757265'==rec['expected_response_body_hex']==rec['peer_response_body_hex'] and rec['response_body_exact'] is True
   assert rec['peer']['tls_version']=='TLSv1.3' and rec['peer']['alpn']=='http/1.1' and rec['peer']['response_body_hex']=='736563757265'
   if sc=='tls-success':assert rec['peer']['close_notify_exchange'] is True and rec['peer']['eof'] is True
   else:assert rec['peer']['fragments']==4 and rec['peer']['close_notify_sent'] is True and rec['peer']['eof'] is True
  elif sc=='tls-untrusted':
   assert rec['exit']==3 and 'code=HTTP_TLS_FAILED' in stderr_bytes.decode() and stdout_bytes==CONTROL_STDOUT and rec['peer'].get('tls_handshake_failed') and 'request_hex' not in rec['peer']
  elif sc=='tls-cancel':
   assert rec['exit']==2 and 'code=X09-DRIVER-001' in stderr_bytes.decode() and stdout_bytes==CONTROL_STDOUT and rec['peer'].get('request_hex') and rec['peer'].get('eof') is True
  elif sc=='tls-abrupt-after-response':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_TLS_FAILED' and 'code=HTTP_TLS_FAILED' in stderr_bytes.decode() and stdout_bytes==CONTROL_STDOUT
   assert rec['peer'].get('request_hex') and rec['peer'].get('abrupt_close') is True and rec['peer'].get('close_notify_sent') is False and rec['peer'].get('response_body_hex')=='736563757265'
  elif sc=='tls-truncated-before-response':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_TLS_FAILED' and 'code=HTTP_TLS_FAILED' in stderr_bytes.decode() and stdout_bytes==CONTROL_STDOUT
   assert rec['peer'].get('request_hex') and rec['peer'].get('abrupt_close') is True and rec['peer'].get('close_notify_sent') is False and rec['peer'].get('closed_without_response') is True and 'response_body_hex' not in rec['peer']
  elif sc=='tls-close-notify-before-response':
   assert rec['exit']==3 and rec['observed_error_code']=='HTTP_PROTOCOL' and 'code=HTTP_PROTOCOL' in stderr_bytes.decode() and stdout_bytes==CONTROL_STDOUT
   assert rec['peer'].get('request_hex') and rec['peer'].get('close_notify_sent') is True and rec['peer'].get('response_sent') is False and 'response_body_hex' not in rec['peer']
 close_stats={}
 for sc in CLOSE:
  subset=[rec for rec in recs if rec['scenario']==sc];secs=[rec['seconds'] for rec in subset]
  assert len(subset)==10 and sorted({rec['case'] for rec in subset})==sorted(['https-'+v for v in VARIANT_NAMES]),sc
  close_stats[sc]=dict(exit=subset[0]['exit'],error_code=subset[0]['observed_error_code'],runs=len(subset),variants=sorted({rec['case'] for rec in subset}),stable=True,min_seconds=min(secs),max_seconds=max(secs))
 assert d['close_drain']['scenarios']==CLOSE and d['close_drain']['repeats']==2 and sorted(d['close_drain']['variants'])==sorted(VARIANT_NAMES)
 caps=d['capabilities'];assert len(caps)==2,(len(caps),[row.get('case') for row in caps])
 rows={row['case']:row for row in caps};assert set(rows)==set(CAP_CASES),(set(rows),set(CAP_CASES))
 for name,row in rows.items():
  assert row['passes']==CAP_CASES[name] and row['representative_passes']==CAP_CASES[name]
  assert '--allow-crypto' not in row['argv'] and '--obf-seed' in row['argv'],row['argv']
  assert row['exit']==2 and row['response']['error']['code']=='X06-RUNTIME-026' and row['response']['exit_code']==2,row
  assert row['status']=='rejected',row
  assert row['old_exe_preserved'] is True and row['no_new_ir'] is True and row['no_success_cache'] is True and row['no_new_ir_absent'] is True,row
  assert isinstance(row['old_exe_sha256'],str) and len(row['old_exe_sha256'])==64
  assert json.loads((probe/(name+'.stdout.log')).read_text(encoding='utf-8'))==row['response']
  assert (probe/(name+'.stderr.log')).is_file()
 result=dict(complete=True,execution_complete=True,capabilities_complete=True,supported_variants=VARIANT_NAMES,blocked_variants=[],builds=9,records=55,capability_calls=2,semantic_comparison=True,body_exact='736563757265',pass_transformations=pass_counts,zero_candidate_records=zero_records,flattening_skips=flatten_skips,close_drain=close_stats,materials=d['materials'],platform=plat,fixture_archives=dict(core_features=fa['core_features'],features=fa['features'],core_members=fa['core_members'],http_members=fa['http_members'],core_abi_count=fa['core_abi_count'],http_abi=fa['http_abi'],core_http_symbols=fa['core_http_symbols'],duplicate_abi_symbols=fa['duplicate_abi_symbols']),compiled_manifest_sha256=sha(manifest_path),receipt_files_bounded=True,private_key_scan='clean')
 if a.output:
  out=P(a.output).resolve();out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8')
 print('verify-macos-tls: OK',sorted(result))
if __name__=='__main__':main()
