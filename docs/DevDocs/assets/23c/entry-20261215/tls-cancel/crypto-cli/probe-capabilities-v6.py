"""23C-TLS-PASSES v6 unauthorized SUB/triple-pass native TLS denial with old artifact preservation."""
import argparse,hashlib,json,os,pathlib,shutil,subprocess
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
p=argparse.ArgumentParser()
for k in ['repo','core','runtime','manifest','work','receipt']:p.add_argument('--'+k,required=True)
a=p.parse_args();repo=P(a.repo).resolve();work=P(a.work).resolve();receipt=P(a.receipt).resolve();work.mkdir(parents=True,exist_ok=True);receipt.mkdir(parents=True,exist_ok=True)
assert not (receipt/'summary.json').exists(),'use a new receipt directory'
assert not any((d/'config.xiao').exists() for d in [work,*work.parents]),'config-free work ancestry required'
env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1')
m=json.loads(P(a.manifest).read_text())
for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
CONTROL='def choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nfor marker in [0, 0, 1, 1]\n    print(choose(marker > 0))\n'
source='import std.http as http\nfrom std.args import argv\n\n'+CONTROL+'\nclient = http.client_open()\ntry\n    response = http.request_tls(client, "GET", argv()[0], [], [], 1000)\n    try\n        body = http.response_body(response)\n        print(http.response_status(response))\n        print(len(body))\n        for value in body\n            print(value)\n    finally\n        http.response_close(response)\nfinally\n    http.client_close(client)\n'
src=work/'https.xiao';src.write_text(source);(receipt/'https.xiao').write_text(source)
cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
cases=[('native-tls-denied-sub',['sub'],['sub']),('native-tls-denied-fla-bcf-sub',['fla','bcf','sub'],['fla','bcf','sub'])]
rows=[]
for case,passes,flags in cases:
 out=work/case;old=b'previous executable';out.write_bytes(old);ir=out.with_suffix('.ll');cache=work/'.xiao-cache'
 before=sorted(str(f.relative_to(work)) for f in cache.rglob('*') if f.is_file()) if cache.exists() else []
 cmd=cli+['build',str(src),'-o',str(out),*['-'+p for p in flags],'--obf-seed','1','--json']
 result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=380);(receipt/(case+'.stdout.log')).write_bytes(result.stdout);(receipt/(case+'.stderr.log')).write_bytes(result.stderr);response=json.loads(result.stdout)
 after=sorted(str(f.relative_to(work)) for f in cache.rglob('*') if f.is_file()) if cache.exists() else []
 row=dict(case=case,passes=passes,representative_passes=flags,argv=cmd,exit=result.returncode,response=response,status='rejected',old_exe_preserved=out.read_bytes()==old,no_new_ir=not ir.exists(),no_success_cache=before==after,old_exe_sha256=sha(out) if out.exists() else None,no_new_ir_absent=not ir.exists())
 rows.append(row)
summary=dict(scope='23C-TLS-PASSES v6 unauthorized SUB/triple-pass native TLS denial',complete=False,records=rows,core_sha256=sha(a.core),runtime_sha256=sha(a.runtime),manifest_sha256=sha(a.manifest),release_authorized=False)
(receipt/'summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8')
for row in rows:
 assert row['exit']==2,row
 assert row['response'].get('error',{}).get('code')=='X06-RUNTIME-026',row
 assert row['old_exe_preserved'] and row['no_new_ir'] and row['no_success_cache'],row
 assert row['exit']==row['response'].get('exit_code')==2,row
summary['complete']=True
(receipt/'summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8')
print('probe-capabilities-v6: OK',[(r['case'],r['exit'],r['response']['error']['code']) for r in rows])
