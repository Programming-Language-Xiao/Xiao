"""23C-TLS-PASSES v5 representative new-pass capability denial with old artifact preservation."""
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
src=work/'tls.xiao';src.write_text('import std.http as http\nclient = http.client_open()\nhttp.request_tls(client, "GET", "https://server.xiao.test:1/", [], [], 100)\n');(receipt/'tls.xiao').write_bytes(src.read_bytes())
cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
out=work/'old-bcf';old=b'previous executable';out.write_bytes(old);ir=out.with_suffix('.ll');cache=work/'.xiao-cache'
before=sorted(str(f.relative_to(work)) for f in cache.rglob('*') if f.is_file()) if cache.exists() else []
cmd=cli+['build',str(src),'-o',str(out),'-bcf','--obf-seed','1','--json']
result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=380);(receipt/'native-tls-denied-bcf.stdout.log').write_bytes(result.stdout);(receipt/'native-tls-denied-bcf.stderr.log').write_bytes(result.stderr);response=json.loads(result.stdout)
after=sorted(str(f.relative_to(work)) for f in cache.rglob('*') if f.is_file()) if cache.exists() else []
row=dict(case='native-tls-denied-bcf',passes=['bcf'],representative_new_pass='bcf',argv=cmd,exit=result.returncode,response=response,status='rejected',old_exe_preserved=out.read_bytes()==old,no_new_ir=not ir.exists(),no_success_cache=before==after,old_exe_sha256=sha(out) if out.exists() else None,no_new_ir_absent=not ir.exists())
rows=[row];summary=dict(scope='23C-TLS-PASSES v5 representative new-pass unauthorized native TLS denial',complete=False,records=rows,core_sha256=sha(a.core),runtime_sha256=sha(a.runtime),manifest_sha256=sha(a.manifest),release_authorized=False)
(receipt/'summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8')
assert result.returncode==2,row
assert response.get('error',{}).get('code')=='X06-RUNTIME-026',row
assert row['old_exe_preserved'] and row['no_new_ir'] and row['no_success_cache'],row
assert row['exit']==response.get('exit_code')==2
summary['complete']=True
(receipt/'summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8')
print('probe-capabilities-v5: OK',row['exit'],response['error']['code'])
