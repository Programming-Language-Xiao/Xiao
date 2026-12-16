"""Diagnostic only: run the fixed plugin's substitution pass on plain CLI IR to locate budget throttling."""
import argparse,hashlib,json,os,pathlib,shutil,subprocess
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def write(p,j):P(p).write_text(json.dumps(j,indent=2)+'\n',encoding='utf-8')
CONTROL='def choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nfor marker in [0, 0, 1, 1]\n    print(choose(marker > 0))\n'
SOURCE='import std.http as http\nfrom std.args import argv\n\n'+CONTROL+'\nclient = http.client_open()\ntry\n    response = http.request_tls(client, "GET", argv()[0], [], [], 1000)\n    try\n        body = http.response_body(response)\n        print(http.response_status(response))\n        print(len(body))\n        for value in body\n            print(value)\n    finally\n        http.response_close(response)\nfinally\n    http.client_close(client)\n'
p=argparse.ArgumentParser()
for k in ['repo','core','runtime','manifest','work','receipt']:p.add_argument('--'+k,required=True)
a=p.parse_args();repo=P(a.repo).resolve();work=P(a.work).resolve();rec=P(a.receipt).resolve();work.mkdir(parents=True,exist_ok=True);rec.mkdir(parents=True,exist_ok=True)
assert not (rec/'sub-budget-diagnostic.json').exists()
assert not any((d/'config.xiao').exists() for d in [work,*work.parents])
m=json.loads(P(a.manifest).read_text())
env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1',CARGO_BUILD_JOBS='2')
for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
src=work/'https.xiao';src.write_text(SOURCE)
out=work/('diag-plain'+('.exe' if os.name=='nt' else ''));ir=work/'diag-plain.ll'
build=cli+['build',str(src),'-o',str(out),'-O0','--json','--allow-crypto','--emit-llvm',str(ir)]
build_result=subprocess.run(build,cwd=work,env=env,capture_output=True,timeout=380);assert build_result.returncode==0,(build_result.stdout,build_result.stderr)
text=ir.read_text();input_lines=[];main_lines=[];inside=False
for line in text.splitlines():
 if line.startswith('define ') and ' @main(' in line:inside=True
 (main_lines if inside else input_lines).append(line)
 if inside and line=='}':inside=False
assert main_lines and not inside
inp=work/'input.ll';inp.write_text('\n'.join(input_lines)+'\n')
opt=next(f['path'] for f in m['files'] if f['role']=='opt');plugin=next(f['path'] for f in m['files'] if f['role']=='plugin')
report_path=work/'report.json';obf_path=work/'obf.ll'
opt_args=['-load-pass-plugin='+plugin,'-passes=obfuscation,verify','-obf-all=substitution(loop=1)','-obf-pipeline-ordering=substitution','-obf-seed=1','-obf-ir-budget-multiplier=128','-obf-deterministic','-obf-verify','-obf-report-json='+str(report_path),'-S',str(inp),'-o',str(obf_path)]
extra=[str(P(opt).parent),str(P(plugin).parent)]+[str(P(f['path']).parent) for f in m['files'] if f['role']=='dependency']
opt_env=env.copy();opt_env['PATH']=os.pathsep.join(dict.fromkeys(extra))+os.pathsep+env.get('PATH','')
opt_result=subprocess.run([opt,*opt_args],cwd=work,env=opt_env,capture_output=True,timeout=300);assert opt_result.returncode==0,opt_result.stderr
report=json.loads(report_path.read_text());sub_total=0;sub_rows=[];budget_limited=[]
for f in report['functions']:
 for ps in f['passes']:
  if ps['id']!='substitution':continue
  count=ps.get('transformations') or 0;sub_total+=count
  if count:sub_rows.append(dict(function=f['name'],transformations=count,eligible_sites=ps.get('eligible_sites'),budget_limited=ps.get('budget_limited')))
  if ps.get('budget_limited'):budget_limited.append(dict(function=f['name'],pass_id=ps['id'],eligible=ps.get('eligible'),eligible_sites=ps.get('eligible_sites'),transformations=count,observation_reason=ps.get('observation_reason')))
write(rec/'sub-budget-diagnostic.json',dict(scope='diagnostic-only manual plugin opt on plain CLI IR; not a successful product CLI build',core_sha256=sha(a.core),plugin_sha256=sha(plugin),plain_emit_ir_sha256=sha(ir),isolated_input_ir_sha256=sha(inp),function_count=len(report['functions']),substitution_transformations_total=sub_total,functions_with_substitution=sub_rows,budget_limited_functions=budget_limited,build_argv=build,opt_argv=[opt,*opt_args]))
print('diagnose-sub: total SUB transformations',sub_total,'budget_limited',[(x['function'],x['observation_reason']) for x in budget_limited])
