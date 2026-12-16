"""23C-TLS-CAP actual CLI builds; local TLS13/HTTP peers and controlled native cancellation."""
import argparse,hashlib,importlib.util,json,os,pathlib,secrets,shutil,socket,ssl,subprocess,threading,time
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def write(p,j):P(p).write_text(json.dumps(j,indent=2)+'\n',encoding='utf-8')
CONTROL='def choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nfor marker in [0, 0, 1, 1]\n    print(choose(marker > 0))\n'
EXPECTED_BODY=b'secure'
def main():
 p=argparse.ArgumentParser()
 p.add_argument('--sources',default='https',help='Optional comma-separated subset, each with its own plain baseline')
 for key in ['repo','core','runtime','sdk','manifest','work','receipt']:p.add_argument('--'+key,required=True)
 a=p.parse_args();repo=P(a.repo).resolve();work=P(a.work).resolve();rec=P(a.receipt).resolve();work.mkdir(parents=True,exist_ok=True);rec.mkdir(parents=True,exist_ok=True);m=json.loads(P(a.manifest).read_text());http=P(a.runtime).parent/'http'/('xiao_runtime_http.lib' if os.name=='nt' else 'libxiao_runtime_http.a');assert http.is_file()
 assert not (rec/'summary.json').exists(),'use a new receipt directory; do not overwrite previous outcomes'
 assert not (work/'.xiao-cache/xiao.obfuscation.v1').exists(),'fresh isolated cache required'
 assert not any((d/'config.xiao').exists() for d in [work,*work.parents]),'config-free work ancestry required'
 spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
 env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1',CARGO_BUILD_JOBS='2')
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
 cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
 fixtures=repo/'docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures';cert=work/'server.pem';cert.write_text(ssl.DER_cert_to_PEM_cert((fixtures/'server.der').read_bytes()));key=work/'server-key.pem'
 convert=subprocess.run([shutil.which('openssl'),'pkey','-inform','DER','-in',str(fixtures/'server-key.pk8'),'-out',str(key)],capture_output=True);assert convert.returncode==0,convert.stderr
 context=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER);context.minimum_version=context.maximum_version=ssl.TLSVersion.TLSv1_3;context.set_alpn_protocols(['http/1.1']);context.load_cert_chain(str(cert),str(key))
 # Self-signed matching-name certificate valid across the fixture fixed wall (2026-12-05).
 badcert=work/'untrusted.pem';badkey=work/'untrusted-key.pem';csr=work/'untrusted.csr'
 for command in [[shutil.which('openssl'),'req','-new','-newkey','rsa:2048','-nodes','-keyout',str(badkey),'-out',str(csr),'-subj','/CN=server.xiao.test'],[shutil.which('openssl'),'ca','-selfsign','-batch','-config',str(work/'ca.cnf'),'-keyfile',str(badkey),'-in',str(csr),'-out',str(badcert),'-startdate','20260101000000Z','-enddate','20280101000000Z']]:
  if 'ca' in command:
   (work/'index').write_text('');(work/'serial').write_text('01');(work/'ca.cnf').write_text('[ca]\ndefault_ca=c\n[c]\ndatabase='+str(work/'index').replace('\\','/')+'\nserial='+str(work/'serial').replace('\\','/')+'\nnew_certs_dir='+str(work).replace('\\','/')+'\ndefault_md=sha256\npolicy=p\nx509_extensions=e\n[p]\ncommonName=supplied\n[e]\nsubjectAltName=DNS:server.xiao.test\nbasicConstraints=critical,CA:false\n')
  generated=subprocess.run(command,capture_output=True);assert generated.returncode==0,generated.stderr
 badcontext=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER);badcontext.minimum_version=badcontext.maximum_version=ssl.TLSVersion.TLSv1_3;badcontext.set_alpn_protocols(['http/1.1']);badcontext.load_cert_chain(str(badcert),str(badkey));write(rec/'tls-peer-config.json',dict(tls='TLSv1.3 only',alpn='http/1.1',trusted_server_der_sha256=sha(fixtures/'server.der'),untrusted_cert_pem_sha256=sha(badcert),untrusted_certificate='self-signed, matching SAN, valid 2026-01-01 to 2028-01-01; never trusted',private_keys='temporary only'))
 rows=[];builds=[];goldens={}
 sources={}
 for name,operation in [('http','request'),('https','request_tls')]:
  sources[name]='import std.http as http\nfrom std.args import argv\n\n'+CONTROL+'\nclient = http.client_open()\ntry\n    response = http.'+operation+'(client, "GET", argv()[0], [], [], 1000)\n    try\n        body = http.response_body(response)\n        print(http.response_status(response))\n        print(len(body))\n        for value in body\n            print(value)\n    finally\n        http.response_close(response)\nfinally\n    http.client_close(client)\n'
 sources['resources']='import std.http as http\n\n'+CONTROL+'\nindex = 0\nwhile index < 40\n    client = http.client_open()\n    http.client_close(client)\n    http.client_close(client)\n    index = index + 1\nprint(index)\n'
 sources['server']='import std.http as http\n\n'+CONTROL+'\nserver = http.server_listen("127.0.0.1", 0)\ntry\n    request = http.server_next(server, 4000)\n    try\n        print(http.request_method(request))\n        print(http.request_path(request))\n        http.server_reply(request, 200, [], [111, 107])\n    finally\n        http.server_discard(request)\nfinally\n    http.server_close(server)\nhttp.server_close(server)\nprint("closed")\n'
 sources['server-discard']=sources['server'].replace('        http.server_reply(request, 200, [], [111, 107])\n','')
 sources['server-exit-drain']='import std.http as http\n\n'+CONTROL+'\nserver = http.server_listen("127.0.0.1", 0)\nrequest = http.server_next(server, 4000)\nprint(http.request_path(request))\n'
 if a.sources:sources={name:sources[name] for name in a.sources.split(',')}
 def save(done=False):write(rec/'summary.json',dict(scope='actual CLI plain/FLA/FLA-repeat and actual executable loopback runs',builds=builds,records=rows,complete=done,materials=dict(core_sha256=sha(a.core),runtime_sha256=sha(a.runtime),http_sha256=sha(http),manifest_sha256=sha(a.manifest),cert_sha256=sha(fixtures/'server.der'),root_sha256=sha(fixtures/'root.der')),network='loopback only; fixed fixture DNS mapping only server.xiao.test',release_authorized=False))
 def run_case(binary,scenario,label):
  info=dict(scenario=scenario,case=label,peer_events=[],errors=[]);rows.append(info);save();childenv=os.environ.copy();childenv.update(NO_COLOR='1');args=[];listener=None;thread=None;done=threading.Event();port_file=work/(label+'-'+scenario+'.port');port_file.unlink(missing_ok=True);cancel=work/(label+'-'+scenario+'.cancel');cancel.unlink(missing_ok=True)
  is_server=scenario.startswith('server');is_tls=scenario.startswith('tls');peer_result={}
  if is_server:childenv['XIAO_B8_TEST_LISTEN_PORT_FILE']=str(port_file)
  elif scenario!='resources':
   listener=socket.socket();listener.settimeout(8);listener.bind(('127.0.0.1',0));listener.listen();port=listener.getsockname()[1];host='server.xiao.test' if scenario in ['tls-success','tls-untrusted','tls-cancel'] else '127.0.0.1';args=[('https' if is_tls else 'http')+'://'+host+':'+str(port)+'/hello']
   if is_tls:childenv['XIAO_B8_TEST_LOOPBACK_TLS']='1'
  if scenario in ['http-cancel','tls-cancel']:
   nonce=secrets.token_hex(16);childenv.update(XIAO_INTERNAL_RUN_ENVIRONMENT_NONCE=nonce,XIAO_INTERNAL_RUN_CANCEL_FILE=str(cancel));args=['--__xiao-run-control='+nonce,*args]
  proc=subprocess.Popen([str(binary),*args],env=childenv,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
  def peer():
   try:
    if is_server:
     deadline=time.monotonic()+8
     while not port_file.exists():
      assert time.monotonic()<deadline and proc.poll() is None,'server readiness timeout';time.sleep(.01)
     port=int(port_file.read_text());s=socket.create_connection(('127.0.0.1',port),timeout=5);s.settimeout(8);s.sendall(b'GET /hello HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n');data=b''
     try:
      while True:
       b=s.recv(65536)
       if not b:break
       data+=b
     except (ConnectionResetError,ConnectionAbortedError):pass
     s.close();peer_result.update(eof=True,response_hex=data.hex(),port=port)
     if scenario=='server':assert data.startswith(b'HTTP/1.1 200 OK') and data.endswith(b'\r\n\r\nok'),data
     else:assert not data,data
    elif scenario!='resources':
     s,_=listener.accept();s.settimeout(8);peer_result['accepted']=True
     if is_tls:
      try:s=(badcontext if scenario=='tls-untrusted' else context).wrap_socket(s,server_side=True);peer_result.update(tls_version=s.version(),alpn=s.selected_alpn_protocol())
      except ssl.SSLError as e:
       peer_result.update(tls_handshake_failed=True,tls_error=str(e));s.close();return
     data=b''
     while b'\r\n\r\n' not in data:
      b=s.recv(4096)
      if not b:break
      data+=b
     peer_result['request_hex']=data.hex()
     if scenario in ['http-cancel','tls-cancel']:cancel.write_bytes(b'1')
     elif scenario in ['http-timeout']:pass
     elif scenario=='http-peer-close':s.close();peer_result['closed_without_response']=True;return
     else:s.sendall(b'HTTP/1.1 200 OK\r\nContent-Length: '+str(len(EXPECTED_BODY)).encode()+b'\r\nConnection: close\r\n\r\n'+EXPECTED_BODY);peer_result['response_body_hex']=EXPECTED_BODY.hex()
     if is_tls and scenario=='tls-success':
      try:s=s.unwrap();peer_result['close_notify_exchange']=True
      except ssl.SSLError as e:peer_result['close_notify_sent_peer_closed']=str(e)
     try:
      b=s.recv(1);peer_result['eof']=b==b''
     except (ConnectionResetError,ConnectionAbortedError):peer_result['eof']=True
     s.close()
   except BaseException as e:info['errors'].append(repr(e))
   finally:done.set()
  if scenario!='resources':thread=threading.Thread(target=peer,daemon=True);thread.start()
  begin=time.monotonic()
  try:stdout,stderr=proc.communicate(timeout=15)
  except subprocess.TimeoutExpired:proc.kill();stdout,stderr=proc.communicate();info['errors'].append('process timeout killed')
  if thread:thread.join(timeout=10)
  if listener:listener.close()
  info.update(exit=proc.returncode,stdout_hex=stdout.hex(),stderr_hex=stderr.hex(),seconds=time.monotonic()-begin,peer=peer_result,process_reaped=proc.poll() is not None,peer_thread_finished=not thread or not thread.is_alive());(rec/(label+'-'+scenario+'.run.stdout.log')).write_bytes(stdout);(rec/(label+'-'+scenario+'.run.stderr.log')).write_bytes(stderr)
  try:
   assert not info['errors'] and info['peer_thread_finished'],info
   expected={'http-success':(0,None),'tls-success':(0,None),'tls-cancel':(2,'X09-DRIVER-001'),'tls-name':(3,'HTTP_TLS_FAILED'),'tls-untrusted':(3,'HTTP_TLS_FAILED'),'http-timeout':(3,'HTTP_TIMEOUT'),'http-peer-close':(3,'HTTP_PROTOCOL'),'http-cancel':(2,'X09-DRIVER-001'),'resources':(0,None),'server':(0,None),'server-discard':(0,None),'server-exit-drain':(0,None)}[scenario]
   info.update(expected_runtime_exit=expected[0],expected_error_code=expected[1],expected_failure=expected[1] is not None)
   assert proc.returncode==expected[0],info
   if expected[1]:assert ('code='+expected[1]).encode() in stderr,info
   else:assert not stderr,info
   if scenario in ['http-success','tls-success']:
    expected_stdout=b'0\n0\n1\n1\n200\n6\n'+b''.join(str(byte).encode()+b'\n' for byte in EXPECTED_BODY)
    assert stdout==expected_stdout,info
    lines=stdout.splitlines()
    body=bytes(int(value) for value in lines[6:])
    assert lines[4]==b'200' and lines[5]==str(len(EXPECTED_BODY)).encode() and body==EXPECTED_BODY,(body,info)
    assert peer_result.get('response_body_hex')==EXPECTED_BODY.hex(),info
    info.update(observed_response_body_hex=body.hex(),expected_response_body_hex=EXPECTED_BODY.hex(),response_body_exact=True,peer_response_body_hex=peer_result['response_body_hex'])
   if scenario=='resources':assert stdout==b'0\n0\n1\n1\n40\n'
   if scenario=='tls-success':assert peer_result['tls_version']=='TLSv1.3' and peer_result['alpn']=='http/1.1'
   if scenario in ['tls-name','tls-untrusted']:assert peer_result.get('tls_handshake_failed') and 'request_hex' not in peer_result
   value=(proc.returncode,stdout,stderr)
   if label.endswith('-plain'):goldens[scenario]=value
   else:assert value==goldens[scenario],('semantic difference',info)
   if is_server:
    try:s=socket.create_connection(('127.0.0.1',peer_result['port']),timeout=.3);s.close();raise AssertionError('listener remained live')
    except OSError:info['listener_closed_after_exit']=True
   info['status']='success';save()
  except BaseException as e:info.update(status='failed',error=repr(e));save();raise
 save()
 for name,source in sources.items():
  src=work/(name+'.xiao');src.write_text(source);(rec/(name+'.xiao')).write_text(source)
  for variant,passes,hit in [('plain',[],None),('fla',['fla'],False),('repeat',['fla'],True)]:
   label=name+'-'+variant;out=work/(label+('.exe' if os.name=='nt' else ''));old=b'previous tls/cancel executable';out.write_bytes(old);ir=out.with_suffix('.ll');cache=work/'.xiao-cache/xiao.obfuscation.v1';before=sorted(p.name for p in cache.iterdir()) if cache.exists() else [];cmd=cli+['build',str(src),'-o',str(out),'-O0','--json']+['-'+p for p in passes]
   if name=='https':cmd+=['--allow-crypto']
   if passes:cmd+=['--obf-seed','1']
   result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=380);(rec/(label+'.stdout.log')).write_bytes(result.stdout);(rec/(label+'.stderr.log')).write_bytes(result.stderr);row=dict(case=label,argv=cmd,exit=result.returncode,response=json.loads(result.stdout));builds.append(row)
   if result.returncode:row.update(status='failed',old_preserved=out.read_bytes()==old,no_new_ir=not ir.exists(),no_success_cache=before==(sorted(p.name for p in cache.iterdir()) if cache.exists() else []));save();raise AssertionError(row)
   row.update(status='success',exe_sha256=sha(out))
   if passes:
    identity=helper.embedded(out);write(rec/(label+'.identity.json'),identity);assert identity['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1';assert 'http' in identity['runtime_link_inputs']['components'] and sha(http) in json.dumps(identity['runtime_link_inputs']);assert any(e['pass']=='fla' and sum(f['transformations'] for f in e['functions'])>0 for e in identity['report']['passes']);row['cache_hit']=json.loads(row['response']['value']['value'])['cache_hit'];assert row['cache_hit']==hit
    if variant=='repeat':assert row['exe_sha256']==builds[-2]['exe_sha256']
   save()
   scenarios={'http':['http-success','http-timeout','http-peer-close','http-cancel'],'https':['tls-success','tls-untrusted','tls-cancel'],'resources':['resources'],'server':['server'],'server-discard':['server-discard'],'server-exit-drain':['server-exit-drain']}[name]
   for scenario in scenarios:run_case(out,scenario,label if variant=='plain' else name+'-'+variant)
 save(True)
if __name__=='__main__':main()
