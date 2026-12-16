"""Actual CLI capability rejection/authorization for source, cached bytecode, archives and native builds."""
import argparse,hashlib,json,os,pathlib,shutil,subprocess
P=pathlib.Path
p=argparse.ArgumentParser()
for k in ['repo','core','runtime','manifest','work','receipt']:p.add_argument('--'+k,required=True)
a=p.parse_args();repo=P(a.repo).resolve();work=P(a.work).resolve();receipt=P(a.receipt).resolve();work.mkdir(parents=True,exist_ok=True);receipt.mkdir(parents=True,exist_ok=True)
assert not (receipt/'summary.json').exists()
env=os.environ.copy();env.update(XIAO_CORE_PATH=a.core,XIAO_RUNTIME_LIBRARY=a.runtime,XIAO_HOME=str(work/'home'),NO_COLOR='1')
m=json.loads(P(a.manifest).read_text())
for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
src=work/'crypto.xiao';src.write_text('import std.csprng as csprng\nsecret = csprng.read(8)\nprint(csprng.size(secret))\ncsprng.destroy(secret)\n');(receipt/'crypto.xiao').write_bytes(src.read_bytes())
cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];rows=[]
def call(name,args,success,code=None):
 cmd=cli+args+['--json'];result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=380);(receipt/(name+'.stdout.log')).write_bytes(result.stdout);(receipt/(name+'.stderr.log')).write_bytes(result.stderr)
 row=dict(case=name,argv=cmd,exit=result.returncode,response=json.loads(result.stdout));rows.append(row);(receipt/'summary.json').write_text(json.dumps(dict(complete=False,records=rows),indent=2)+'\n')
 assert (result.returncode==0)==success,row
 if code:assert code in json.dumps(row['response']),row
 row['status']='success' if success else 'rejected'
 return row
for flags,name,ok in [([], 'none',False),(['--allow-environment'],'environment',False),(['--allow-crypto'],'crypto',True),(['--allow-crypto','--allow-environment'],'both',True)]:call('source-'+name,['run',str(src),*flags],ok,None if ok else 'X06-RUNTIME-026')
call('shortcut',[''+str(src),'--allow-crypto'],True)
# Source runs produce real .xiaoc cache entries; preserve exact selected bytes and origin.
files=list(work.rglob('*.xiaoc'))
(receipt/'xiaoc-discovery.json').write_text(json.dumps([str(f) for f in files],indent=2)+'\n')
if files:
 bytecode=work/'selected.xiaoc';bytecode.write_bytes(files[0].read_bytes())
 for grant in [False,True]:call('xiaoc-'+str(grant),['run',str(bytecode),*(['--allow-crypto'] if grant else [])],grant,None if grant else 'X06-RUNTIME-026')
archive=work/'crypto.xar';call('archive-build',['build',str(src),'-xar','-o',str(archive)],True)
for grant in [False,True]:call('archive-'+str(grant),['run','-xar',str(archive),*(['--allow-crypto'] if grant else [])],grant,None if grant else 'X06-RUNTIME-026')
# Actual TLS intrinsic must be rejected before linking with neither or environment-only grants.
tls=work/'tls.xiao';tls.write_text('import std.http as http\nclient = http.client_open()\nhttp.request_tls(client, "GET", "https://server.xiao.test:1/", [], [], 100)\n')
for obf in [False,True]:
 out=work/('old-obf' if obf else 'old-plain');out.write_bytes(b'previous executable');before=sorted(str(f.relative_to(work)) for f in work.rglob('*') if f.is_file() and 'xiao.obfuscation.v1' in str(f))
 call('native-tls-denied-'+str(obf),['build',str(tls),'-o',str(out),*(['-fla','--obf-seed','1'] if obf else [])],False,'X06-RUNTIME-026')
 after=sorted(str(f.relative_to(work)) for f in work.rglob('*') if f.is_file() and 'xiao.obfuscation.v1' in str(f));assert out.read_bytes()==b'previous executable' and before==after and not out.with_suffix('.ll').exists()
 rows[-1].update(old_exe_preserved=True,no_new_ir=True,no_success_cache=True)
(receipt/'summary.json').write_text(json.dumps(dict(complete=True,records=rows,xiaoc_actual=bool(files),core_sha256=hashlib.sha256(P(a.core).read_bytes()).hexdigest()),indent=2)+'\n')
