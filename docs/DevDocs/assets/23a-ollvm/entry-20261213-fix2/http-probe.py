"""Loopback real Xiao HTTP and explicit response/client close, no public network."""
import http.server
import json
import os
import pathlib
import subprocess
import threading

recipe=pathlib.Path(__file__).resolve().parent
work=pathlib.Path('/root/23fix2-work/http');work.mkdir(parents=True,exist_ok=True)
out=recipe/'linux/http';out.mkdir(parents=True,exist_ok=True)
sdk='/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/'
events=[]
class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version='HTTP/1.1'
    def do_GET(self):
        events.append(dict(method=self.command,path=self.path))
        self.send_response(200);self.send_header('Content-Length','2');self.send_header('Connection','close')
        self.end_headers();self.wfile.write(b'ok')
    def log_message(self,*args): pass
server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
source='''import std.http as http
client = http.client_open()
try
    response = http.request(client, "GET", "http://127.0.0.1:PORT/hello", [], [], 5000)
    try
        print(http.response_status(response))
        print(len(http.response_body(response)))
    finally
        http.response_close(response)
finally
    http.client_close(client)
print("closed")
'''.replace('PORT',str(server.server_port))
suite=work/'suite.json';suite.write_text(json.dumps({'http-close':[source,42,'200\n2\nclosed\n',0,None]}))
env=dict(os.environ);env['PATH']='/root/.cargo/bin:'+env['PATH']
commands=[]
def run(args):
    r=subprocess.run([str(x) for x in args],env=env,capture_output=True,timeout=900)
    commands.append(dict(argv=[str(x) for x in args],exit=r.returncode,stdout_hex=r.stdout.hex(),stderr_hex=r.stderr.hex()))
    (out/'orchestration.json').write_text(json.dumps(commands,indent=2))
    if r.returncode: raise RuntimeError(r.stderr.decode(errors='replace'))
try:
    run(['python3',recipe/'generate.py','--core','/root/23fix2-target/debug/xiao-core',
        '--runtime','/root/23fix2-http/libxiao_runtime.a','--llvm',sdk,'--work',work/'real',
        '--out',out/'real','--fixtures',suite])
    run(['python3',recipe/'../entry-20261213-fix/matrix.py','--opt',sdk+'opt','--clang',sdk+'clang',
        '--objdump',sdk+'llvm-objdump','--plugin','/root/23fix-build-final/Obfuscator.so',
        '--work',work/'matrix','--out',out/'matrix','--input','http-close='+str(work/'real/http-close.ll'),
        '--link-arg','/root/23fix2-http/http/libxiao_runtime_http.a','--link-arg','/root/23fix2-http/libxiao_runtime.a',
        '--link-arg=-lpthread','--link-arg=-ldl','--link-arg=-lm'])
    rows=json.loads((out/'matrix/matrix.json').read_text())
    assert len(rows)==32 and all(r.get('status')=='executed' and
        (not r['passes'] or r.get('repeat_equal')) for r in rows)
    assert len(events)==161 and all(e==dict(method='GET',path='/hello') for e in events)
finally:
    server.shutdown();server.server_close()
    (out/'host-events.json').write_text(json.dumps(dict(events=events,count=len(events),
        note='HTTP loopback only; TLS/cancellation/resource-zero not measured'),indent=2))
