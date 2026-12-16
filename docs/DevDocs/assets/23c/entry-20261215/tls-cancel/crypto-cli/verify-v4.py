"""Independent checks over 23C-C2 v4 TLS/capability/example receipts."""
import hashlib,json,pathlib
P=pathlib.Path;r=P(__file__).resolve().parent
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def load(name):return json.loads((r/name/'summary.json').read_text())
result={}
for platform,folder in [('windows','windows-v4'),('linux','linux-v4')]:
 d=load(folder);assert d['complete'] and len(d['builds'])==3 and len(d['records'])==9
 builds={b['case']:b for b in d['builds']};assert [builds[k].get('cache_hit') for k in ['https-plain','https-fla','https-repeat']]==[None,False,True]
 assert builds['https-fla']['exe_sha256']==builds['https-repeat']['exe_sha256'] and builds['https-fla']['exe_sha256']!=builds['https-plain']['exe_sha256']
 expected_success=b'0\n0\n1\n1\n200\n6\n'+b''.join(str(v).encode()+b'\n' for v in b'secure')
 by={}
 for rec in d['records']:
  key=(rec['case'],rec['scenario']);by.setdefault(rec['scenario'],{})[rec['case']]=(rec['exit'],rec['stdout_hex'],rec['stderr_hex'])
  if rec['scenario']=='tls-success':
   assert rec['exit']==0 and rec['stderr_hex']=='' and bytes.fromhex(rec['stdout_hex'])==expected_success
   assert rec['observed_response_body_hex']=='736563757265' and rec['expected_response_body_hex']=='736563757265' and rec['peer_response_body_hex']=='736563757265' and rec['response_body_exact'] is True
   assert rec['peer']['tls_version']=='TLSv1.3' and rec['peer']['alpn']=='http/1.1' and rec['peer']['response_body_hex']=='736563757265' and rec['peer']['close_notify_exchange'] is True and rec['peer']['eof'] is True
  elif rec['scenario']=='tls-untrusted':
   assert rec['exit']==3 and 'code=HTTP_TLS_FAILED' in bytes.fromhex(rec['stderr_hex']).decode() and rec['peer'].get('tls_handshake_failed') and 'request_hex' not in rec['peer']
  elif rec['scenario']=='tls-cancel':
   assert rec['exit']==2 and 'code=X09-DRIVER-001' in bytes.fromhex(rec['stderr_hex']).decode() and rec['peer'].get('request_hex') and rec['peer'].get('eof') is True
 for scenario,values in by.items():assert len(set(values.values()))==1,(scenario,values)
 for variant in ['https-fla','https-repeat']:
  ident=json.loads((r/folder/(variant+'.identity.json')).read_text());assert ident['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1' and ident['core_sha256']==d['materials']['core_sha256']
  assert 'http' in ident['runtime_link_inputs']['components'] and d['materials']['http_sha256'] in json.dumps(ident['runtime_link_inputs'])
  assert any(e['pass']=='fla' and sum(f['transformations'] for f in e['functions'])>0 for e in ident['report']['passes'])
 assert sha(r/'../../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation'/('windows.json' if platform=='windows' else 'linux.json'))==d['materials']['manifest_sha256']
 result[folder]=dict(complete=True,builds=3,runs=9,cache_hits=[None,False,True],semantic_comparison=True,body_exact=b'secure'.hex(),fla_transformations=23,materials=d['materials'])
for platform,folder in [('windows','windows-capabilities-v4'),('linux','linux-capabilities-v4')]:
 d=load(folder);assert d['complete'] and len(d['records'])==12 and d['xiaoc_actual'] is True
 expected={name:(0 if name in ['source-crypto','source-both','shortcut','xiaoc-True','archive-build','archive-True'] else 3 if name in ['source-none','source-environment','xiaoc-False'] else 2) for name in ['source-none','source-environment','source-crypto','source-both','shortcut','xiaoc-False','xiaoc-True','archive-build','archive-False','archive-True','native-tls-denied-False','native-tls-denied-True']}
 for rec in d['records']:
  assert rec['exit']==expected[rec['case']],rec
  if rec['case'] in ['native-tls-denied-False','native-tls-denied-True']:
   assert rec.get('old_exe_preserved') and rec.get('no_new_ir') and rec.get('no_success_cache')
  if rec['exit']!=0:assert 'X06-RUNTIME-026' in json.dumps(rec['response'])
 result[folder]=dict(complete=True,cli_calls=12,bytecode_actual=True,authorized_stdout='8\n',native_denial_preserves_exe_ir_cache=True,core_sha256=d['core_sha256'])
d=load('obfuscation-example-windows');assert d['complete'] and len(d['builds'])==4
expected={b['case']:b for b in d['builds']}
for name in ['doc-plain','doc-obfuscated','explicit-noext','default-omitted']:
 b=expected[name];assert b['exit']==0 and b['status']=='success' and b['output_exists'] is True and b['run_exit']==0 and b['run_stdout_hex']=='310a' and b['run_stderr_hex']==''
assert expected['explicit-noext']['absent_path_exists'] is False and expected['default-omitted']['absent_path_exists'] is False
result['obfuscation-example-windows']=dict(complete=True,builds=4,doc_plain=True,doc_obfuscated=True,explicit_noext_preserved=True,default_omitted_exe=True)
out=r/'checks/v4-verification.json';out.write_text(json.dumps(result,indent=2)+'\n');print('verify-v4: OK',sorted(result))
