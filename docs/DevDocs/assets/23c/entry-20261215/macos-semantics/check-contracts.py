"""Synthetic contracts only: no macOS CLI execution or acceptance evidence."""
import importlib.util,json,pathlib,subprocess,sys,tempfile
import yaml
P=pathlib.Path;root=P(__file__).resolve().parent;repo=root.parents[5]
spec=importlib.util.spec_from_file_location('probe',root/'probe-macos-semantics.py');probe=importlib.util.module_from_spec(spec);spec.loader.exec_module(probe)
configs=probe.configurations();assert len(configs)==32 and len({(n,tuple(p)) for n,p in configs})==32
successes=[(n,p) for n,p in configs if p and probe.expected_code(n,p) is None];assert len(successes)==24 and len(configs)+len(successes)==56
expected_refusals=[(n,p) for n,p in configs if probe.expected_code(n,p) is not None]
assert len(expected_refusals)==4
for name,passes in configs:
 assert probe.expected_code(name,passes)==('X11-CLI-OBF-008' if name=='control' and 'sub' in passes else None)
base=dict(old_preserved=True,no_new_ir=True,no_success_cache=True,repeat=False,expected_code='X11-CLI-OBF-008',code='X11-CLI-OBF-008',stage='zero-changed')
probe.validate_rejection(base)
budget_checks=[]
for name,passes in configs:
 for stage in ['ir-growth-or-size','pass-budget-throttled','upstream-budget-skip']:
  bad=dict(base,source=name,passes=passes,expected_code=probe.expected_code(name,passes),code='X11-CLI-OBF-007',stage=stage)
  try:probe.validate_rejection(bad)
  except AssertionError:budget_checks.append(dict(source=name,passes=passes,stage=stage))
  else:raise AssertionError('budget regression admitted: '+str(bad))
rejection_checks=[]
for key,value in [('old_preserved',False),('no_new_ir',False),('no_success_cache',False),('repeat',True),('code','X11-PROTOCOL-007'),('stage','backend-or-link'),('expected_code',None)]:
 bad={**base,key:value}
 try:probe.validate_rejection(bad)
 except AssertionError:rejection_checks.append(key)
 else:raise AssertionError('invalid refusal admitted: '+key)
workflow=yaml.load((repo/'.github/workflows/ollvm-probe.yml').read_text(encoding='utf-8'),Loader=yaml.BaseLoader);steps=workflow['jobs']['product-arm64']['steps'];name='Actual new semantic corpus, counted SUB and expected triple refusals';index=next(i for i,s in enumerate(steps) if s.get('name')==name)
assert steps[index-1]['name']=='Actual HTTP xiao build CLI, archive identity and cache recovery'
assert not any(k in steps[index] for k in ['if','continue-on-error']);run=steps[index]['run']
for token in ['set -euo pipefail','--summary "$OBF_RECEIPT/macos-semantics.json"','--work "$OBF_WORK/macos-semantics"','--sdk "$OBF_SDK"','release/libxiao_runtime.a','debug/xiao-core','macos.json']:assert token in run
freeze=next(s for s in steps if s.get('name')=='Freeze evidence even after a failed stage');assert '--require-semantics' in freeze['run'] and '--require-http' in freeze['run'] and freeze['if']=='always()'
assert '--require-semantics' not in json.dumps(workflow['jobs']['macos-arm64'])
fixtures=[]
with tempfile.TemporaryDirectory(prefix='23c-semantics-contract-') as tmp:
 for label,flags,product,faults,http,semantics,passed in [
  ('legacy',[],True,True,None,None,True),
  ('legacy-http',['--require-http'],True,True,True,None,True),
  ('missing-semantics',['--require-http','--require-semantics'],True,True,True,None,False),
  ('partial-semantics',['--require-http','--require-semantics'],True,True,True,False,False),
  ('complete',['--require-http','--require-semantics'],True,True,True,True,True),
  ('missing-http',['--require-http','--require-semantics'],True,True,None,True,False),
  ('missing-product',['--require-http','--require-semantics'],False,True,True,True,False),
  ('missing-faults',['--require-http','--require-semantics'],True,False,True,True,False),
  ('semantics-only-option',['--require-semantics'],True,True,None,True,True),
 ]:
  d=P(tmp)/label;d.mkdir()
  for filename,complete in [('product.json',product),('real-opt-faults.json',faults),('http.json',http),('macos-semantics.json',semantics)]:
   if complete is not None:(d/filename).write_text(json.dumps(dict(complete=complete)))
  r=subprocess.run([sys.executable,str(repo/'docs/DevDocs/assets/23b/entry-20261213/finalize-probe.py'),'--finalize',str(d),*flags],capture_output=True,text=True);v=json.loads((d/'verdict.json').read_text());assert (r.returncode==0)==passed and v['all_required_probes_complete']==passed
  assert v['product_complete']==product and v['real_opt_faults_complete']==faults and v['http_complete']==(http is True) and v['semantics_complete']==(semantics is True) and not v['release_ready']
  assert (d/'artifact-manifest.json').is_file();fixtures.append(dict(case=label,exit=r.returncode,verdict=v))
 # Old initialize invocation still works and never requires semantic files.
 d=P(tmp)/'initialize';env=__import__('os').environ.copy();env.update(GITHUB_REPOSITORY='fixture/local',GITHUB_RUN_ID='0')
 r=subprocess.run([sys.executable,str(repo/'docs/DevDocs/assets/23b/entry-20261213/finalize-probe.py'),'--initialize',str(d)],cwd=repo,env=env,capture_output=True);assert r.returncode==0 and (d/'run.json').is_file()
(root/'checks').mkdir(exist_ok=True)
(root/'checks/contracts.json').write_text(json.dumps(dict(scope='synthetic verdict and workflow/policy contracts only',initial_cells=32,expected_success_initial_cells=28,expected_rejected_initial_cells=4,expected_repeat_cells=24,expected_total_builds=56,budget_rejections_blocked=budget_checks,invalid_rejections_blocked=rejection_checks,verdict_fixtures=fixtures,legacy_initialize=True,passed=True,macos_executed=False),indent=2)+'\n')
print('32 cells: 28 required success, 4 OBF-008; 24 repeats; all96 budget-refusal regressions blocked; nine verdict fixtures passed')
