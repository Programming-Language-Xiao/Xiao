"""23C-MACOS-EDGE: macOS arm64 actual CLI wrong-SAN, close/drain concurrency/stress and capability recheck."""
import argparse,hashlib,importlib.util,json,os,pathlib,platform,re,secrets,shutil,socket,ssl,subprocess,sys,threading,time
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def write(p,j):P(p).write_text(json.dumps(j,indent=2)+'\n',encoding='utf-8')
CONTROL='def choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nfor marker in [0, 0, 1, 1]\n    print(choose(marker > 0))\n'
EXPECTED_BODY=b'secure'
CONTROL_STDOUT=b'0\n0\n1\n1\n'
SUCCESS_STDOUT=CONTROL_STDOUT+b'200\n6\n'+b''.join(str(byte).encode()+b'\n' for byte in EXPECTED_BODY)
SOURCE='import std.http as http\nfrom std.args import argv\n\n'+CONTROL+'\nclient = http.client_open()\ntry\n    response = http.request_tls(client, "GET", argv()[0], [], [], 1000)\n    try\n        body = http.response_body(response)\n        print(http.response_status(response))\n        print(len(body))\n        for value in body\n            print(value)\n    finally\n        http.response_close(response)\nfinally\n    http.client_close(client)\n'
VARIANTS=[('plain',[],None),('fla',['fla'],False),('fla-bcf-sub',['fla','bcf','sub'],False)]
EXPECTED_PASSES={'fla':['fla'],'fla-bcf-sub':['sub','bcf','fla']}
BASE_SCENARIOS=['tls-success','tls-untrusted','tls-wrong-san']
CLOSE_SCENARIOS=['tls-abrupt-after-response','tls-truncated-before-response','tls-close-notify-before-response','tls-fragmented-drain','tls-handshake-early-close','tls-partial-record-close','tls-slow-fragmented-cancel','tls-half-close-after-response']
REPEATS={'plain':3,'fla':2,'fla-bcf-sub':3}
EXPLICIT_EXPECT={'tls-success':(0,None),'tls-untrusted':(3,'HTTP_TLS_FAILED'),'tls-wrong-san':(3,'HTTP_TLS_FAILED'),'tls-abrupt-after-response':(3,'HTTP_TLS_FAILED'),'tls-truncated-before-response':(3,'HTTP_TLS_FAILED'),'tls-close-notify-before-response':(3,'HTTP_PROTOCOL'),'tls-fragmented-drain':(0,None),'tls-slow-fragmented-cancel':(2,'X09-DRIVER-001')}
NOVEL_SCENARIOS=['tls-handshake-early-close','tls-partial-record-close','tls-half-close-after-response']
CONCURRENT_GROUPS=[('concurrent-fragmented-drain','tls-fragmented-drain',['https-plain','https-fla','https-fla-bcf-sub','https-plain']),('concurrent-slow-cancel','tls-slow-fragmented-cancel',['https-plain','https-fla','https-fla-bcf-sub','https-plain']),('concurrent-abrupt-close','tls-abrupt-after-response',['https-plain','https-fla','https-fla-bcf-sub','https-plain'])]
CAP_CASES=[('native-tls-denied-plain',[]),('native-tls-denied-fla-bcf-sub',['fla','bcf','sub'])]
RESPONSE=b'HTTP/1.1 200 OK\r\nContent-Length: '+str(len(EXPECTED_BODY)).encode()+b'\r\nConnection: close\r\n\r\n'+EXPECTED_BODY
FRAGMENTS=[b'HTTP/1.1 200 OK\r\n',b'Content-Length: 6\r\nConnection: close\r\n\r\n',b'sec',b'ure']
FIXTURE_HOST_ENV='XIAO_B8_TEST_TLS_HOST'
ISOLATED_ENV_KEYS=['XIAO_B8_TEST_TLS_HOST','XIAO_B8_TEST_LOOPBACK_TLS','XIAO_INTERNAL_RUN_ENVIRONMENT_NONCE','XIAO_INTERNAL_RUN_CANCEL_FILE']
def error_code(stderr):
 m=re.search(rb'code=([A-Z0-9_-]+)',stderr)
 return m.group(1).decode() if m else None
def require_platform():
 if sys.platform!='darwin' or platform.machine()!='arm64':
  raise SystemExit('probe-macos-edge requires macOS arm64 (darwin/arm64); refusing to fabricate macOS evidence on '+sys.platform+'/'+platform.machine())
 if not ssl.HAS_TLSv1_3:
  raise SystemExit('probe-macos-edge requires Python ssl with TLS 1.3; got '+ssl.OPENSSL_VERSION)
def tool_version(argv):
 try:return subprocess.run(argv,capture_output=True,text=True,timeout=15).stdout.strip()
 except (OSError,subprocess.SubprocessError):return None
def last_application_record(wire):
 records=[];offset=0
 while offset+5<=len(wire):
  kind=wire[offset];length=int.from_bytes(wire[offset+3:offset+5],'big');end=offset+5+length
  if end>len(wire):break
  if kind==23:records.append((offset,end))
  offset=end
 return records[-1] if records else (0,len(wire))
def main():
 p=argparse.ArgumentParser(description=__doc__)
 for key in ['repo','core','runtime','sdk','manifest','work','receipt']:p.add_argument('--'+key,required=True)
 p.add_argument('--http',help='Optional explicit fixture HTTP archive; defaults to a sibling http/ directory of --runtime')
 a=p.parse_args();require_platform()
 repo=P(a.repo).resolve();work=P(a.work).resolve();rec=P(a.receipt).resolve();core=P(a.core).resolve();runtime=P(a.runtime).resolve();manifest=P(a.manifest).resolve();sdk=P(a.sdk).resolve()
 http=P(a.http).resolve() if a.http else runtime.parent/'http'/('xiao_runtime_http.lib' if os.name=='nt' else 'libxiao_runtime_http.a')
 for path in [core,runtime,http,manifest]:assert path.is_file(),('missing required material',str(path))
 assert sdk.is_dir(),('missing --sdk directory',str(sdk))
 work.mkdir(parents=True,exist_ok=True);rec.mkdir(parents=True,exist_ok=True);m=json.loads(manifest.read_text(encoding='utf-8'))
 assert not (rec/'summary.json').exists(),'use a new receipt directory; do not overwrite previous outcomes'
 assert not (work/'.xiao-cache/xiao.obfuscation.v1').exists(),'fresh isolated cache required'
 assert not any((d/'config.xiao').exists() for d in [work,*work.parents]),'config-free work ancestry required'
 spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
 env=os.environ.copy()
 for key in ISOLATED_ENV_KEYS:env.pop(key,None)
 env.update(XIAO_CORE_PATH=str(core),XIAO_RUNTIME_LIBRARY=str(runtime),XIAO_HOME=str(work/'home'),NO_COLOR='1',CARGO_BUILD_JOBS='2')
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
 cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0],'bun must be installed and discoverable on PATH'
 openssl=shutil.which('openssl');assert openssl,'openssl CLI must be installed and discoverable on PATH'
 openssl_version=tool_version([openssl,'version'])
 fixtures=repo/'docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures'
 cert=work/'server.pem';key=work/'server-key.pem';badcert=work/'untrusted.pem';badkey=work/'untrusted-key.pem';csr=work/'untrusted.csr'
 rows=[];builds=[];goldens={};blocked=[];close_variants=[];capabilities=[];cap_complete=False
 capwork=work/'capabilities'
 def cleanup():
  for cache in [work/'.xiao-cache',capwork/'.xiao-cache',work/'home',capwork/'home',capwork/'.xiao-staging']:
   shutil.rmtree(cache,ignore_errors=True)
  for staging in [*work.glob('.xiao-obf-*'),*capwork.glob('.xiao-obf-*')]:
   shutil.rmtree(staging,ignore_errors=True)
  for name in ['server-key.pem','untrusted-key.pem','untrusted.csr','server.pem','untrusted.pem','ca.cnf','index','serial']:
   try:(work/name).unlink(missing_ok=True)
   except OSError:pass
 try:
  cert.write_text(ssl.DER_cert_to_PEM_cert((fixtures/'server.der').read_bytes()))
  convert=subprocess.run([openssl,'pkey','-inform','DER','-in',str(fixtures/'server-key.pk8'),'-out',str(key)],capture_output=True)
  if convert.returncode:
   (rec/'openssl-pkey.stderr.log').write_bytes(convert.stderr)
  assert convert.returncode==0,('openssl pkey conversion failed',convert.stderr)
  context=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER);context.minimum_version=context.maximum_version=ssl.TLSVersion.TLSv1_3;context.set_alpn_protocols(['http/1.1']);context.load_cert_chain(str(cert),str(key))
  # Self-signed matching-name certificate valid across the fixture fixed wall (2026-12-05).
  (work/'index').write_text('');(work/'serial').write_text('01');(work/'ca.cnf').write_text('[ca]\ndefault_ca=c\n[c]\ndatabase='+str(work/'index').replace('\\','/')+'\nserial='+str(work/'serial').replace('\\','/')+'\nnew_certs_dir='+str(work).replace('\\','/')+'\ndefault_md=sha256\npolicy=p\nx509_extensions=e\n[p]\ncommonName=supplied\n[e]\nsubjectAltName=DNS:server.xiao.test\nbasicConstraints=critical,CA:false\n')
  commands=[('csr',[openssl,'req','-new','-newkey','rsa:2048','-nodes','-keyout',str(badkey),'-out',str(csr),'-subj','/CN=server.xiao.test']),('ca',[openssl,'ca','-selfsign','-batch','-config',str(work/'ca.cnf'),'-keyfile',str(badkey),'-in',str(csr),'-out',str(badcert),'-startdate','20260101000000Z','-enddate','20280101000000Z'])]
  for label,command in commands:
   generated=subprocess.run(command,capture_output=True)
   if generated.returncode:
    (rec/('openssl-'+label+'.stdout.log')).write_bytes(generated.stdout);(rec/('openssl-'+label+'.stderr.log')).write_bytes(generated.stderr)
   assert generated.returncode==0,(label,generated.stderr)
  # Keep the untrusted leaf certificate in receipts while private keys stay temporary.
  shutil.copyfile(badcert,rec/'untrusted-public.pem')
  badcontext=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER);badcontext.minimum_version=badcontext.maximum_version=ssl.TLSVersion.TLSv1_3;badcontext.set_alpn_protocols(['http/1.1']);badcontext.load_cert_chain(str(badcert),str(badkey))
  write(rec/'tls-peer-config.json',dict(tls='TLSv1.3 only',alpn='http/1.1',trusted_server_der_sha256=sha(fixtures/'server.der'),trusted_root_der_sha256=sha(fixtures/'root.der'),trusted_leaf_dns_san='server.xiao.test',untrusted_cert_pem_sha256=sha(badcert),untrusted_certificate='self-signed, matching SAN, valid 2026-01-01 to 2028-01-01; never trusted',wrong_san='trusted fixture leaf (SAN DNS:server.xiao.test) served for URL host wrong.xiao.test via explicit fixture env XIAO_B8_TEST_TLS_HOST; rejected by WebPKI name check',wrong_san_host='wrong.xiao.test',fixture_tls_host_env=FIXTURE_HOST_ENV,fixture_tls_host_env_scope='child fixture process environment only; removed from build and capability environments',private_keys='temporary only; written under work and removed before exit',close_drain=dict(scenarios=CLOSE_SCENARIOS,repeats_by_variant=REPEATS,definitions={'tls-abrupt-after-response':'complete HTTP response then TCP close without TLS close_notify','tls-truncated-before-response':'TLS handshake and encrypted request received, then TCP close without response or close_notify','tls-close-notify-before-response':'TLS handshake and encrypted request received, clean close_notify, no response','tls-fragmented-drain':'response sent as 4 TLS records with 0.05s delays then clean close_notify','tls-handshake-early-close':'accept TCP, read early ClientHello bytes, close without ServerHello','tls-partial-record-close':'complete TLS handshake and encrypted request, write full response inside TLS layer, send only the first half of the first encrypted TLS record over TCP then close','tls-slow-fragmented-cancel':'send first response fragment, write native cancel file, continue sending remaining fragments slowly; cancellation observed during fragmented response drain','tls-half-close-after-response':'complete HTTP response then TCP write half-close without TLS close_notify; read side kept open until peer closes'}),concurrency=dict(groups=[dict(name=g,scenario=s,members=mem,bound='each member is an independent process and loopback connection') for g,s,mem in CONCURRENT_GROUPS]),python=platform.python_version(),python_ssl=ssl.OPENSSL_VERSION,openssl=openssl_version))
  def save(done=False):
   wrong={}
   for variant,_,_ in VARIANTS:
    label='https-'+variant;w=next((r for r in rows if r['case']==label and r['scenario']=='tls-wrong-san'),None);u=next((r for r in rows if r['case']==label and r['scenario']=='tls-untrusted'),None)
    if w and u:wrong[variant]=dict(wrong_san=dict(exit=w.get('exit'),error_code=w.get('observed_error_code'),stdout_hex=w.get('stdout_hex'),stderr_hex=w.get('stderr_hex'),peer_tls_error=w.get('peer',{}).get('tls_error')),untrusted=dict(exit=u.get('exit'),error_code=u.get('observed_error_code'),stdout_hex=u.get('stdout_hex'),stderr_hex=u.get('stderr_hex'),peer_tls_error=u.get('peer',{}).get('tls_error')),public_diagnostic_identical=((w.get('exit'),w.get('stdout_hex'),w.get('stderr_hex'))==(u.get('exit'),u.get('stdout_hex'),u.get('stderr_hex'))),peer_error_identical=(w.get('peer',{}).get('tls_error')==u.get('peer',{}).get('tls_error')))
   write(rec/'summary.json',dict(scope='actual CLI TLS trusted wrong-SAN, close/drain concurrency/stress and capability recheck (macOS arm64)',platform=dict(os='macos',machine=platform.machine(),system=platform.platform(),python=platform.python_version(),python_ssl=ssl.OPENSSL_VERSION,tls13=bool(ssl.HAS_TLSv1_3),openssl=openssl_version),variants=[dict(variant=v,passes=ps) for v,ps,_ in VARIANTS],builds=builds,records=rows,execution_complete=done,complete=bool(done and not blocked and cap_complete),blocked_variants=blocked,base_scenarios=BASE_SCENARIOS,close_drain=dict(scenarios=CLOSE_SCENARIOS,repeats_by_variant=REPEATS,variants=close_variants,concurrency_groups=[dict(name=g,scenario=s,members=mem) for g,s,mem in CONCURRENT_GROUPS]),wrong_san=wrong,capabilities=capabilities,capabilities_complete=cap_complete,materials=dict(core_sha256=sha(core),runtime_sha256=sha(runtime),http_sha256=sha(http),manifest_sha256=sha(manifest),cert_sha256=sha(fixtures/'server.der'),root_sha256=sha(fixtures/'root.der'),source_sha256=sha(work/'https.xiao') if (work/'https.xiao').exists() else None),fixture_tls_host_env=FIXTURE_HOST_ENV,fixture_tls_host_env_scope='child fixture process environment only; removed from build and capability environments',network='loopback only; fixture DNS mapping server.xiao.test plus explicit wrong.xiao.test alias only under b8-evidence',release_authorized=False))
  def peer_worker(listener,scenario,peer_result,cancel):
   try:
    s,_=listener.accept();s.settimeout(8);peer_result['accepted']=True
    if scenario=='tls-handshake-early-close':
     try:
      data=s.recv(4096);peer_result['early_hello_bytes']=len(data)
     except OSError as e:peer_result['early_recv_error']=repr(e)
     peer_result.update(closed_during_handshake=True,handshake_closed_early=True)
     try:s.close()
     except OSError:pass
     return
    if scenario=='tls-partial-record-close':
     incoming=ssl.MemoryBIO();outgoing=ssl.MemoryBIO()
     def flush():
      wire=outgoing.read()
      if wire:s.sendall(wire)
      return len(wire)
     try:
      obj=context.wrap_bio(incoming,outgoing,server_side=True)
      while True:
       try:
        obj.do_handshake();flush();break
       except ssl.SSLWantReadError:
        flush();data=s.recv(65536)
        if not data:raise EOFError('EOF during handshake')
        incoming.write(data)
      peer_result.update(tls_version=obj.version(),alpn=obj.selected_alpn_protocol())
      req=b''
      while b'\r\n\r\n' not in req:
       try:
        chunk=obj.read(4096)
        if not chunk:break
        req+=chunk
       except ssl.SSLWantReadError:
        data=s.recv(65536)
        if not data:break
        incoming.write(data)
      peer_result['request_hex']=req.hex()
      obj.write(RESPONSE);wire=outgoing.read()
      start,end=last_application_record(wire);record=wire[start:end];cut=max(1,len(record)//2)
      s.sendall(record[:cut])
      peer_result.update(partial_record_bytes_sent=cut,partial_record_original_bytes=len(record),partial_record_wire_bytes=len(wire),partial_record_truncated=cut<len(record),response_sent=False,abrupt_close=True,close_notify_sent=False)
      time.sleep(0.05)
      s.shutdown(socket.SHUT_WR)
      peer_result['tcp_write_half_closed']=True
      try:
       peer_result['eof']=s.recv(1)==b''
      except (OSError,ssl.SSLError):peer_result['eof']=True
     except (ssl.SSLError,OSError,EOFError) as e:
      peer_result.update(tls_handshake_failed=True,tls_error=str(e))
     try:s.close()
     except OSError:pass
     return
    ctx=badcontext if scenario=='tls-untrusted' else context
    peer_result['trusted_leaf_used']=(scenario!='tls-untrusted')
    if scenario=='tls-untrusted':peer_result['untrusted_self_signed_matching_name']=True
    if scenario=='tls-wrong-san':peer_result.update(trusted_leaf_used=True,certificate_dns_mismatch=True,expected_server_dns_name='server.xiao.test',requested_host='wrong.xiao.test')
    try:s=ctx.wrap_socket(s,server_side=True);peer_result.update(tls_version=s.version(),alpn=s.selected_alpn_protocol())
    except (ssl.SSLError,OSError) as e:
     peer_result.update(tls_handshake_failed=True,tls_error=str(e))
     try:s.close()
     except OSError:pass
     return
    data=b''
    while b'\r\n\r\n' not in data:
     b=s.recv(4096)
     if not b:break
     data+=b
    peer_result['request_hex']=data.hex()
    if scenario=='tls-truncated-before-response':
     try:s.close()
     except OSError:pass
     peer_result.update(closed_without_response=True,response_sent=False,abrupt_close=True,close_notify_sent=False);return
    if scenario=='tls-close-notify-before-response':
     try:s=s.unwrap();peer_result.update(close_notify_sent=True,response_sent=False)
     except ssl.SSLError as e:peer_result.update(close_notify_sent=False,response_sent=False,unwrap_error=str(e))
     try:s.close()
     except OSError:pass
     return
    if scenario=='tls-abrupt-after-response':
     try:
      s.sendall(RESPONSE);peer_result.update(response_body_hex=EXPECTED_BODY.hex(),response_sent=True,abrupt_close=True,close_notify_sent=False)
     except (OSError,ssl.SSLError) as e:peer_result.update(response_send_error=repr(e),abrupt_close=True,close_notify_sent=False)
     try:s.close()
     except OSError:pass
     return
    if scenario=='tls-fragmented-drain':
     for part in FRAGMENTS:
      s.sendall(part);time.sleep(.05)
     peer_result.update(response_body_hex=EXPECTED_BODY.hex(),response_sent=True,fragments=len(FRAGMENTS),fragment_delay_seconds=.05)
     try:s=s.unwrap();peer_result['close_notify_sent']=True
     except ssl.SSLError as e:peer_result.update(close_notify_sent=False,unwrap_error=str(e))
     try:
      peer_result['eof']=s.recv(1)==b''
     except (ConnectionResetError,ConnectionAbortedError,BrokenPipeError,ssl.SSLError,OSError):peer_result['eof']=True
     try:s.close()
     except OSError:pass
     return
    if scenario=='tls-slow-fragmented-cancel':
     peer_result.update(response_sent=True,fragments_planned=len(FRAGMENTS),fragment_delay_seconds=.10)
     try:
      s.sendall(FRAGMENTS[0]);peer_result['fragments_sent']=1
      time.sleep(.05);cancel.write_bytes(b'1');peer_result['cancel_file_written']=True;peer_result['fragments_before_cancel']=1
      for part in FRAGMENTS[1:]:
       time.sleep(.10);s.sendall(part);peer_result['fragments_sent']=peer_result.get('fragments_sent',0)+1
      peer_result['response_body_hex']=EXPECTED_BODY.hex()
     except (ConnectionResetError,ConnectionAbortedError,BrokenPipeError,ssl.SSLError,OSError) as e:
      peer_result['send_error_after_cancel']=repr(e)
     try:peer_result['eof']=s.recv(1)==b''
     except (ConnectionResetError,ConnectionAbortedError,BrokenPipeError,ssl.SSLError,OSError):peer_result['eof']=True
     try:s.close()
     except OSError:pass
     return
    if scenario=='tls-half-close-after-response':
     try:
      s.sendall(RESPONSE);peer_result['response_body_hex']=EXPECTED_BODY.hex();peer_result['response_sent']=True
      s.shutdown(socket.SHUT_WR);peer_result.update(tcp_write_half_closed=True,close_notify_sent=False)
     except (OSError,ssl.SSLError) as e:peer_result['half_close_error']=repr(e)
     try:peer_result['eof']=s.recv(1)==b''
     except (ConnectionResetError,ConnectionAbortedError,BrokenPipeError,ssl.SSLError,OSError):peer_result['eof']=True
     try:s.close()
     except OSError:pass
     return
    s.sendall(RESPONSE);peer_result['response_body_hex']=EXPECTED_BODY.hex();peer_result['response_sent']=True
    if scenario=='tls-success':
     try:s=s.unwrap();peer_result['close_notify_exchange']=True
     except ssl.SSLError as e:peer_result['close_notify_sent_peer_closed']=str(e)
    try:peer_result['eof']=s.recv(1)==b''
    except (ConnectionResetError,ConnectionAbortedError,BrokenPipeError,ssl.SSLError,OSError):peer_result['eof']=True
    try:s.close()
    except OSError:pass
   except BaseException as e:peer_result.setdefault('errors',[]).append(repr(e))
  def run_case(binary,scenario,label,iteration=None,group=None,member=None,update_golden=False,barrier=None):
   suffix=('-r'+str(iteration)) if iteration is not None else ''
   group_suffix=('-'+group+'-m'+str(member)) if group is not None else ''
   run_tag=label+'-'+scenario+suffix+group_suffix
   info=dict(scenario=scenario,case=label,iteration=iteration,peer_events=[],errors=[])
   if group is not None:info.update(concurrency_group=group,concurrency_member=member,concurrency_size=4)
   childenv=env.copy()
   for key in ISOLATED_ENV_KEYS:childenv.pop(key,None)
   childenv.update(NO_COLOR='1',XIAO_B8_TEST_LOOPBACK_TLS='1')
   host='wrong.xiao.test' if scenario=='tls-wrong-san' else 'server.xiao.test'
   if scenario=='tls-wrong-san':childenv[FIXTURE_HOST_ENV]='wrong.xiao.test'
   listener=socket.socket();listener.settimeout(8);listener.bind(('127.0.0.1',0));listener.listen();port=listener.getsockname()[1]
   args=['https://'+host+':'+str(port)+'/hello'];cancel=work/(run_tag+'.cancel');cancel.unlink(missing_ok=True);peer_result={}
   if scenario=='tls-slow-fragmented-cancel':
    nonce=secrets.token_hex(16);childenv.update(XIAO_INTERNAL_RUN_ENVIRONMENT_NONCE=nonce,XIAO_INTERNAL_RUN_CANCEL_FILE=str(cancel));args=['--__xiao-run-control='+nonce,*args]
   proc=subprocess.Popen([str(binary),*args],env=childenv,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
   done_evt=threading.Event();thread=threading.Thread(target=peer_worker,args=(listener,scenario,peer_result,cancel),daemon=True);thread.start()
   if barrier is not None:
    try:barrier.wait(timeout=10)
    except threading.BrokenBarrierError:info['errors'].append('concurrency barrier broken')
   begin=time.monotonic()
   try:stdout,stderr=proc.communicate(timeout=15)
   except subprocess.TimeoutExpired:proc.kill();stdout,stderr=proc.communicate();info['errors'].append('process timeout killed')
   thread.join(timeout=10);listener.close()
   info.update(exit=proc.returncode,stdout_hex=stdout.hex(),stderr_hex=stderr.hex(),seconds=time.monotonic()-begin,peer=peer_result,observed_error_code=error_code(stderr),process_reaped=proc.poll() is not None,peer_thread_finished=not thread.is_alive())
   if scenario=='tls-wrong-san':info['tls_host_alias_env']='wrong.xiao.test';info['tls_host_alias_env_name']=FIXTURE_HOST_ENV;info['url_host']=host;info['fixture_host_env_in_child_only']=True
   (rec/(run_tag+'.run.stdout.log')).write_bytes(stdout);(rec/(run_tag+'.run.stderr.log')).write_bytes(stderr)
   try:
    assert not info['errors'] and info['peer_thread_finished'] and info['process_reaped'],info
    assert not peer_result.get('errors'),peer_result
    info.update(expected_runtime_exit=EXPLICIT_EXPECT.get(scenario,(None,None))[0] if scenario in EXPLICIT_EXPECT else None,expected_error_code=EXPLICIT_EXPECT.get(scenario,(None,None))[1] if scenario in EXPLICIT_EXPECT else None,differential_only=scenario in NOVEL_SCENARIOS)
    if scenario in EXPLICIT_EXPECT:
     exp=EXPLICIT_EXPECT[scenario];assert proc.returncode==exp[0],info
     if exp[1]:
      assert ('code='+exp[1]).encode() in stderr,info
      assert stdout==CONTROL_STDOUT,info
     else:assert not stderr,info
    else:
     assert stdout==CONTROL_STDOUT or (proc.returncode==0 and not stderr and stdout.startswith(CONTROL_STDOUT)),info
     if proc.returncode!=0:
      assert stdout==CONTROL_STDOUT,info
      assert info['observed_error_code'] is not None,info
     else:assert not stderr and stdout==SUCCESS_STDOUT,info
    if scenario in ['tls-success','tls-fragmented-drain']:
     assert stdout==SUCCESS_STDOUT,info
     lines=stdout.splitlines();body=bytes(int(value) for value in lines[6:])
     assert lines[4]==b'200' and lines[5]==str(len(EXPECTED_BODY)).encode() and body==EXPECTED_BODY,(body,info)
     assert peer_result.get('response_body_hex')==EXPECTED_BODY.hex(),info
     info.update(observed_response_body_hex=body.hex(),expected_response_body_hex=EXPECTED_BODY.hex(),response_body_exact=True,peer_response_body_hex=peer_result['response_body_hex'])
     assert peer_result['tls_version']=='TLSv1.3' and peer_result['alpn']=='http/1.1'
    if scenario=='tls-success':assert peer_result.get('close_notify_exchange') is True and peer_result.get('eof') is True
    if scenario=='tls-fragmented-drain':assert peer_result.get('fragments')==len(FRAGMENTS) and peer_result.get('close_notify_sent') is True and peer_result.get('eof') is True and peer_result.get('response_sent') is True
    if scenario=='tls-untrusted':
     assert peer_result.get('tls_handshake_failed') and 'request_hex' not in peer_result and peer_result.get('trusted_leaf_used') is False and peer_result.get('untrusted_self_signed_matching_name') is True
    if scenario=='tls-wrong-san':
     assert peer_result.get('tls_handshake_failed') and 'request_hex' not in peer_result and peer_result.get('trusted_leaf_used') is True and peer_result.get('certificate_dns_mismatch') is True and peer_result.get('expected_server_dns_name')=='server.xiao.test' and peer_result.get('requested_host')=='wrong.xiao.test'
    if scenario=='tls-abrupt-after-response':
     assert peer_result.get('request_hex') and peer_result.get('abrupt_close') is True and peer_result.get('close_notify_sent') is False and peer_result.get('response_body_hex')==EXPECTED_BODY.hex() and peer_result.get('tls_version')=='TLSv1.3' and peer_result.get('alpn')=='http/1.1'
    if scenario=='tls-truncated-before-response':
     assert peer_result.get('request_hex') and peer_result.get('abrupt_close') is True and peer_result.get('close_notify_sent') is False and peer_result.get('closed_without_response') is True and 'response_body_hex' not in peer_result and peer_result.get('tls_version')=='TLSv1.3' and peer_result.get('alpn')=='http/1.1'
    if scenario=='tls-close-notify-before-response':
     assert peer_result.get('request_hex') and peer_result.get('close_notify_sent') is True and peer_result.get('response_sent') is False and 'response_body_hex' not in peer_result and peer_result.get('tls_version')=='TLSv1.3' and peer_result.get('alpn')=='http/1.1'
    if scenario=='tls-slow-fragmented-cancel':
     assert peer_result.get('request_hex') and peer_result.get('eof') is True and peer_result.get('tls_version')=='TLSv1.3' and peer_result.get('alpn')=='http/1.1' and peer_result.get('cancel_file_written') is True and peer_result.get('fragments_before_cancel')==1 and peer_result.get('fragments_sent',0)>=1
    if scenario=='tls-handshake-early-close':
     assert peer_result.get('closed_during_handshake') is True and peer_result.get('handshake_closed_early') is True and 'request_hex' not in peer_result
    if scenario=='tls-partial-record-close':
     assert peer_result.get('request_hex') and peer_result.get('partial_record_truncated') is True and peer_result.get('partial_record_bytes_sent',0)>0 and peer_result.get('close_notify_sent') is False
    if scenario=='tls-half-close-after-response':
     assert peer_result.get('request_hex') and peer_result.get('tcp_write_half_closed') is True and peer_result.get('close_notify_sent') is False and peer_result.get('response_body_hex')==EXPECTED_BODY.hex()
    value=(proc.returncode,stdout,stderr);key=(scenario,iteration)
    if update_golden and label=='https-plain':
     if key in goldens:assert goldens[key]==value,('plain repeat unstable',info)
     if iteration is not None and iteration>0 and (scenario,0) in goldens:assert value==goldens[(scenario,0)],('plain repeat unstable',info)
     goldens[key]=value
    else:assert key in goldens and value==goldens[key],('semantic difference',key,info)
    info['status']='success'
   except BaseException as e:info.update(status='failed',error=repr(e))
   return info
  save()
  src=work/'https.xiao';src.write_bytes(SOURCE.encode('utf-8'));(rec/'https.xiao').write_bytes(SOURCE.encode('utf-8'))
  binaries={}
  for variant,passes,expect_hit in VARIANTS:
   label='https-'+variant;out=work/(label+'-artifact');old=b'previous tls/cancel executable';out.write_bytes(old);ir=out.with_suffix('.ll');cache=work/'.xiao-cache/xiao.obfuscation.v1';before=sorted(p.name for p in cache.iterdir()) if cache.exists() else [];cmd=cli+['build',str(src),'-o',str(out),'-O0','--json']+['-'+p for p in passes]+['--allow-crypto']+(['--obf-seed','1'] if passes else [])
   result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=380);(rec/(label+'.stdout.log')).write_bytes(result.stdout);(rec/(label+'.stderr.log')).write_bytes(result.stderr);response=json.loads(result.stdout);row=dict(case=label,variant=variant,passes=passes,argv=cmd,exit=result.returncode,response=response);builds.append(row)
   if result.returncode:
    after=sorted(p.name for p in cache.iterdir()) if cache.exists() else [];err=response.get('error',{})
    row.update(status='failed',error_code=err.get('code'),error_phase=err.get('phase'),old_exe_preserved=out.read_bytes()==old,no_new_ir=not ir.exists(),no_success_cache=before==after)
    save();raise AssertionError(row)
   row.update(status='success',exe_sha256=sha(out),old_exe_replaced=out.read_bytes()!=old)
   if passes:
    identity=helper.embedded(out);write(rec/(label+'.identity.json'),identity)
    assert identity['domain']=='xiao.obfuscation.v1' and identity['target'].startswith('triple=aarch64-apple-darwin;'),identity.get('target')
    assert identity['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1' and identity['tools']['budget']=='23c-128x-64MiB-300s-1GiB-v1'
    assert identity['config']['passes']==EXPECTED_PASSES[variant] and identity['config']['seed']=='1'
    assert identity['core_sha256']==sha(core)
    link=identity['runtime_link_inputs'];assert 'http' in link['components'] and sha(http) in json.dumps(link)
    archive_hashes={item['sha256'] for item in link['archives']};assert sha(http) in archive_hashes and sha(runtime) in archive_hashes
    assert len(link['http_inputs'])==len(m['http_link_inputs']),(len(link['http_inputs']),len(m['http_link_inputs']))
    for entry in link['http_inputs']:assert len(entry['sha256'])==64,entry
    counts={entry['pass']:sum(f['transformations'] for f in entry['functions']) for entry in identity['report']['passes']};assert list(counts)==EXPECTED_PASSES[variant] and all(v>0 for v in counts.values()),counts
    changed={entry['pass']:len(entry['changed_functions']) for entry in identity['report']['passes']};assert all(v>0 for v in changed.values()),changed
    zero_records={entry['pass']:sum(1 for f in entry['functions'] if f.get('eligible') is False and f['transformations']==0 and f.get('reason')=='no_eligible_sites' and f.get('changed') is False) for entry in identity['report']['passes']}
    if 'sub' in counts:assert zero_records['sub']>=1,zero_records
    if variant=='fla-bcf-sub':
     fla_report=next(e for e in identity['report']['passes'] if e['pass']=='fla');skipped=[f for f in fla_report['functions'] if f.get('skipped')]
     assert all(f['skipped'] in ['too few blocks','too many blocks'] and f['transformations']==0 and f.get('changed') is False for f in skipped),fla_report
     assert any(f['skipped']=='too many blocks' for f in skipped),fla_report
    row.update(pass_transformations=counts,changed_functions=changed,zero_candidate_records=zero_records)
    row['cache_hit']=json.loads(response['value']['value'])['cache_hit'];assert row['cache_hit']==expect_hit
    rlabel=label+'-repeat';rout=work/(rlabel+'-artifact');rout.write_bytes(old);rbefore=sorted(p.name for p in cache.iterdir()) if cache.exists() else [];rcmd=cli+['build',str(src),'-o',str(rout),'-O0','--json']+['-'+p for p in passes]+['--allow-crypto','--obf-seed','1']
    rresult=subprocess.run(rcmd,cwd=work,env=env,capture_output=True,timeout=380);(rec/(rlabel+'.stdout.log')).write_bytes(rresult.stdout);(rec/(rlabel+'.stderr.log')).write_bytes(rresult.stderr);rresponse=json.loads(rresult.stdout);rrow=dict(case=rlabel,variant=variant,passes=passes,argv=rcmd,exit=rresult.returncode,response=rresponse);builds.append(rrow)
    assert rresult.returncode==0,rrow
    ridentity=helper.embedded(rout);write(rec/(rlabel+'.identity.json'),ridentity);assert ridentity==identity
    rrow.update(status='success',exe_sha256=sha(rout),cache_hit=json.loads(rresponse['value']['value'])['cache_hit']);assert rrow['cache_hit'] is True and rrow['exe_sha256']==row['exe_sha256']
    rrow['cache_entries_before']=len(rbefore);rrow['cache_entries_after']=len(sorted(p.name for p in cache.iterdir()) if cache.exists() else [])
    assert rrow['cache_entries_before']==rrow['cache_entries_after'] and rrow['cache_entries_before']>0,rrow
   else:row['cache_hit']=None
   binaries[label]=out;save()
  for variant,_,_ in VARIANTS:
   label='https-'+variant
   if variant not in close_variants:close_variants.append(variant)
   for scenario in BASE_SCENARIOS:
    info=run_case(binaries[label],scenario,label,None,update_golden=True);rows.append(info);save()
    assert info['status']=='success',info
   for scenario in CLOSE_SCENARIOS:
    for iteration in range(REPEATS[variant]):
     info=run_case(binaries[label],scenario,label,iteration,update_golden=True);rows.append(info);save()
     assert info['status']=='success',info
  for group,scenario,members in CONCURRENT_GROUPS:
   barrier=threading.Barrier(len(members));results=[None]*len(members);thread_errors=[]
   def worker(index,label):
    try:results[index]=run_case(binaries[label],scenario,label,0,group=group,member=index,update_golden=False,barrier=barrier)
    except BaseException as e:thread_errors.append((index,repr(e)))
   threads=[threading.Thread(target=worker,args=(i,label)) for i,label in enumerate(members)]
   for thread in threads:thread.start()
   for thread in threads:thread.join(timeout=30)
   assert not any(thread.is_alive() for thread in threads),('concurrency thread hung',group)
   for index in range(len(members)):
    info=results[index] or dict(scenario=scenario,case=members[index],iteration=0,concurrency_group=group,concurrency_member=index,concurrency_size=len(members),status='failed',errors=['missing result'])
    rows.append(info);save();assert info.get('status')=='success',info
   assert not thread_errors,thread_errors
  capwork.mkdir(parents=True,exist_ok=True);capenv=env.copy();capenv['XIAO_HOME']=str(capwork/'home');capsrc=capwork/'https.xiao';capsrc.write_bytes(SOURCE.encode('utf-8'))
  for case,flags in CAP_CASES:
   out=capwork/(case+'-artifact');out.write_bytes(b'previous executable');ir=out.with_suffix('.ll');cache=capwork/'.xiao-cache';before=sorted(str(f.relative_to(capwork)) for f in cache.rglob('*') if f.is_file()) if cache.exists() else []
   cmd=cli+['build',str(capsrc),'-o',str(out)]+['-'+p for p in flags]+(['--obf-seed','1'] if flags else [])+['--json']
   result=subprocess.run(cmd,cwd=capwork,env=capenv,capture_output=True,timeout=380);(rec/(case+'.stdout.log')).write_bytes(result.stdout);(rec/(case+'.stderr.log')).write_bytes(result.stderr);response=json.loads(result.stdout);after=sorted(str(f.relative_to(capwork)) for f in cache.rglob('*') if f.is_file()) if cache.exists() else []
   row=dict(case=case,passes=flags,representative_passes=flags,argv=cmd,exit=result.returncode,response=response,status='rejected',old_exe_preserved=out.read_bytes()==b'previous executable',no_new_ir=not ir.exists(),no_success_cache=before==after,old_exe_sha256=sha(out) if out.exists() else None,no_new_ir_absent=not ir.exists())
   capabilities.append(row);save()
   assert row['exit']==2 and response.get('error',{}).get('code')=='X06-RUNTIME-026',row
   assert row['exit']==response.get('exit_code')==2,row
   assert row['old_exe_preserved'] and row['no_new_ir'] and row['no_success_cache'] and row['no_new_ir_absent'],row
   assert '--allow-crypto' not in row['argv'],row
  cap_complete=True;save(True)
  print('probe-macos-edge: OK',[(v,ps) for v,ps,_ in VARIANTS],'records',len(rows),'capabilities',[(r['case'],r['exit'],r['response']['error']['code']) for r in capabilities])
 finally:
  cleanup()
if __name__=='__main__':main()
