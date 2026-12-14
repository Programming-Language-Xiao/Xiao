"""HTTP archive cache evidence using actual CLI and a controlled offline capability denial."""
import argparse,hashlib,importlib.util,json,os,pathlib,shutil,socket,subprocess,sys,threading,time
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser()
 for k in ['repo','core','runtime','http','sdk','manifest','work','receipt']:p.add_argument('--'+k,required=True)
 p.add_argument('--timeout-server',action='store_true',help='Loopback listener accepts but never responds before the HTTP deadline')
 p.add_argument('--summary',help='Optional summary path; defaults to receipt/summary.json')
 a=p.parse_args();repo=P(a.repo).resolve();work=P(a.work);rec=P(a.receipt);work.mkdir(parents=True,exist_ok=True);rec.mkdir(parents=True,exist_ok=True);sdk=P(a.sdk);m=json.loads(P(a.manifest).read_text());ext='.exe' if os.name=='nt' else ''
 work=work.resolve();rec=rec.resolve();summary=P(a.summary).resolve() if a.summary else rec/'summary.json';summary.parent.mkdir(parents=True,exist_ok=True)
 assert not any(parent.joinpath('config.xiao').exists() for parent in [work,*work.parents]), 'probe requires config-free ancestors'
 cache=work/'.xiao-cache/xiao.obfuscation.v1';assert not cache.exists(), 'HTTP probe requires a fresh isolated cache'
 spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
 baseline=work/'base';variant=work/'variant'
 for root in [baseline,variant]:
  (root/'http').mkdir(parents=True,exist_ok=True);shutil.copyfile(a.runtime,root/P(a.runtime).name);shutil.copyfile(a.http,root/'http'/P(a.http).name)
 source=work/'http.xiao';source.write_text('import std.http as http\n\ndef choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nvalue = 0\nwhile value < 4\n    print(choose(value > 1))\n    value = value + 1\nclient = http.client_open()\ntry\n    response = http.request(client, "GET", "http://127.0.0.1:1/r4-offline", [], [], 50)\n    http.response_close(response)\nfinally\n    http.client_close(client)\n')
 if a.timeout_server:
  listener=socket.socket();listener.bind(('127.0.0.1',0));listener.listen();port=listener.getsockname()[1]
  def serve():
   while True:
    connection,_=listener.accept()
    with connection:time.sleep(1)
  threading.Thread(target=serve,daemon=True).start()
  source.write_text(source.read_text().replace('127.0.0.1:1/','127.0.0.1:'+str(port)+'/'))
 c=work/'unused.c';c.write_text('int xiao_r4_http_unused_marker(void){return 31;}\n');obj=work/'unused.o'
 def tool(label,argv):
  r=subprocess.run(argv,capture_output=True)
  (rec/(label+'.stdout.log')).write_bytes(r.stdout);(rec/(label+'.stderr.log')).write_bytes(r.stderr)
  (rec/(label+'.command.json')).write_text(json.dumps(dict(argv=argv,exit=r.returncode),indent=2)+'\n')
  assert r.returncode==0,(label,r.returncode)
 tool('unused-object',[str(sdk/'bin'/('clang'+ext)),'-c',str(c),'-o',str(obj)])
 changed=variant/'http'/P(a.http).name;tool('archive-variant',[str(sdk/'bin'/('llvm-ar'+ext)),'r',str(changed),str(obj)])
 assert sha(changed)!=sha(a.http)
 cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1')
 assert cli[0], 'bun must be installed and discoverable on PATH'
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
 rows=[];golden=None
 def call(label,root,plain=False,hit=None):
  nonlocal golden
  env['XIAO_RUNTIME_LIBRARY']=str(root/P(a.runtime).name);out=work/(label+'-artifact' if sys.platform=='darwin' else label+'.exe');old=b"previous HTTP EXE";out.write_bytes(old);before=sorted(x.name for x in cache.iterdir()) if cache.exists() else [];cmd=cli+['build',str(source),'-o',str(out),'-O0','--json']+([] if plain else ['-fla','--obf-seed','1']);r=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=360)
  (rec/(label+'.stdout.log')).write_bytes(r.stdout);(rec/(label+'.stderr.log')).write_bytes(r.stderr);j=json.loads(r.stdout);row=dict(case=label,exit=r.returncode,response=j,core_sha256=sha(a.core),manifest_sha256=sha(a.manifest),http_sha256=sha(root/'http'/P(a.http).name),runtime_sha256=sha(root/P(a.runtime).name));rows.append(row)
  if r.returncode:
   row.update(status='failed',old_preserved=out.read_bytes()==old,no_new_ir=not out.with_suffix('.ll').exists(),no_success_cache=(sorted(x.name for x in cache.iterdir()) if cache.exists() else [])==before)
  save(False)
  if r.returncode:assert row['old_preserved'] and row['no_new_ir'] and row['no_success_cache'],row
  assert r.returncode==0,j
  run=subprocess.run([str(out)],capture_output=True,timeout=30);observed=(run.stdout,run.stderr,run.returncode);(rec/(label+'.run.stdout.log')).write_bytes(run.stdout);(rec/(label+'.run.stderr.log')).write_bytes(run.stderr);row.update(status='success',argv=cmd,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex(),runtime_exit=run.returncode,exe_sha256=sha(out))
  if plain:
   assert run.returncode==3 and b'code=HTTP_TIMEOUT' in run.stderr,observed;golden=observed
  else:
   assert observed==golden,(label,observed,golden);public=json.loads(j['value']['value']);row['cache_hit']=public['cache_hit'];assert row['cache_hit']==hit
   identity=helper.embedded(out);(rec/(label+'.identity.json')).write_text(json.dumps(identity,indent=2)+'\n')
   assert 'http' in identity['runtime_link_inputs']['components'],identity['runtime_link_inputs']
   assert sha(root/'http'/P(a.http).name) in json.dumps(identity['runtime_link_inputs']), 'HTTP content not bound'
   http_inputs=identity['runtime_link_inputs']['http_inputs'];assert len(http_inputs)==len(m.get('http_link_inputs',[]))
   for path in m.get('http_link_inputs',[]):assert sha(path) in json.dumps(http_inputs), 'HTTP system input not bound'
  save(False);return row
 def save(done):
  summary.write_text(json.dumps(dict(scope='actual-xiao-build-cli',network='loopback TCP listener accepts without response; no public network' if a.timeout_server else 'controlled offline timeout to 127.0.0.1:1; no public network',records=rows,complete=done,release_authorized=False),indent=2)+'\n')
 save(False)
 call('plain',baseline,True);first=call('base',baseline,hit=False);call('base-repeat',baseline,hit=True);new=call('http-variant',variant,hit=False);repeat=call('http-repeat',variant,hit=True);assert new['exe_sha256']==repeat['exe_sha256'];restored=call('restored',baseline,hit=True);assert first['exe_sha256']==restored['exe_sha256'];save(True)
if __name__=='__main__':main()
