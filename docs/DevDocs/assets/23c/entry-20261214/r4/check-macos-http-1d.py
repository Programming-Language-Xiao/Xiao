"""Local workflow/verdict contract checks; never macOS execution evidence."""
import json,pathlib,subprocess,sys,tempfile
import yaml

P=pathlib.Path;root=P(__file__).resolve().parent;repo=root.parents[5]
workflow=repo/'.github/workflows/ollvm-probe.yml'
document=yaml.load(workflow.read_text(encoding='utf-8'),Loader=yaml.BaseLoader)
assert 'workflow_dispatch' in document['on']
job=document['jobs']['product-arm64'];steps=job['steps']
http=next(i for i,s in enumerate(steps) if s.get('name')=='Actual HTTP xiao build CLI, archive identity and cache recovery')
assert steps[http-1]['name']=='Actual xiao build CLI matrix, seeds, cache and fail closed'
run=steps[http]['run']
assert 'set -euo pipefail' in run and '--timeout-server' not in run
for token in ['--work "$OBF_WORK/http"','--summary "$OBF_RECEIPT/http.json"','--receipt "$OBF_RECEIPT/http"','release/libxiao_runtime_http.a','release/libxiao_runtime.a','debug/xiao-core','--sdk "$OBF_SDK"','macos.json']:
 assert token in run,token
assert not any(key in steps[http] for key in ['continue-on-error','if'])
build=next(s['run'] for s in steps if s.get('name')=='Build this checkout and its Runtime sequentially')
assert '-p xiao-runtime-http --lib -j 2' in build
assert job['env']['CARGO_BUILD_JOBS']=='2'
freeze=next(s for s in steps if s.get('name')=='Freeze evidence even after a failed stage')
assert freeze['if']=='always()' and '--require-http' in freeze['run']

cases=[]
with tempfile.TemporaryDirectory(prefix='23c-1d-verdict-') as temporary:
 for name,product,faults,http_value,required,expected in [
  ('legacy-no-http',True,True,None,False,True),
  ('required-missing-http',True,True,None,True,False),
  ('required-incomplete-http',True,True,False,True,False),
  ('required-complete-http',True,True,True,True,True),
  ('http-cannot-replace-product',False,True,True,True,False),
  ('http-cannot-replace-faults',True,False,True,True,False),
 ]:
  receipt=P(temporary)/name;receipt.mkdir()
  for file,complete in [('product.json',product),('real-opt-faults.json',faults),('http.json',http_value)]:
   if complete is not None:(receipt/file).write_text(json.dumps(dict(complete=complete)))
  argv=[sys.executable,str(repo/'docs/DevDocs/assets/23b/entry-20261213/finalize-probe.py'),'--finalize',str(receipt)]+(['--require-http'] if required else [])
  result=subprocess.run(argv,capture_output=True,text=True)
  verdict=json.loads((receipt/'verdict.json').read_text())
  assert (result.returncode==0)==expected
  assert verdict['product_complete']==product and verdict['real_opt_faults_complete']==faults
  assert verdict['http_complete']==(http_value is True)
  assert verdict['all_required_probes_complete']==expected and not verdict['release_ready']
  assert (receipt/'artifact-manifest.json').is_file()
  cases.append(dict(case=name,passed=True,exit=result.returncode,verdict=verdict))
output=dict(scope='local YAML and synthetic verdict contract tests only; no macOS/HTTP execution',yaml_parse=True,workflow_contract=True,verdict_cases=cases,macos_executed=False)
(root/'macos-http-1d-checks/contracts.json').write_text(json.dumps(output,indent=2)+'\n',encoding='utf-8')
print('YAML/workflow contract and six verdict fixtures passed; no macOS execution')
