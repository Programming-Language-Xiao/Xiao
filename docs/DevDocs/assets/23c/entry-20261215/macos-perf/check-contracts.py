"""Synthetic local fixtures only; not macOS performance evidence."""
import itertools,json,os,pathlib,subprocess,sys,tempfile
import yaml
P=pathlib.Path;root=P(__file__).resolve().parent;repo=root.parents[5];checks=root/'checks';checks.mkdir(exist_ok=True)
w=yaml.load((repo/'.github/workflows/ollvm-probe.yml').read_text(encoding='utf-8'),Loader=yaml.BaseLoader);steps=w['jobs']['product-arm64']['steps'];i=next(i for i,s in enumerate(steps) if s.get('name')=='Actual macOS 128x five cold builds and RSS');assert steps[i]['timeout-minutes']=='55' and not any(k in steps[i] for k in ['if','continue-on-error']);assert 'semantic corpus' in steps[i-1]['name'] and steps[i+1]['name'].startswith('Real opt fault')
for token in ['--summary "$OBF_RECEIPT/perf-128.json"','--work "$OBF_WORK/macos-perf"','--receipt "$OBF_RECEIPT/macos-perf"','set -euo pipefail']:assert token in steps[i]['run']
freeze=next(s for s in steps if s.get('name')=='Freeze evidence even after a failed stage');assert freeze['if']=='always()' and all(flag in freeze['run'] for flag in ['--require-http','--require-semantics','--require-perf']);assert '--require-perf' not in json.dumps(w['jobs']['macos-arm64'])
fixtures=[]
with tempfile.TemporaryDirectory(prefix='23c-perf-contract-') as tmp:
 # Old optional arguments retain their exact gates; new perf missing/partial never passes.
 cases=[([],True,True,None,None,None,True),(['--require-http'],True,True,True,None,None,True),(['--require-http','--require-semantics'],True,True,True,True,None,True)]
 for product,fault,http,sem,perf in [(True,True,True,True,None),(True,True,True,True,False),(True,True,True,True,True),(False,True,True,True,True),(True,False,True,True,True),(True,True,False,True,True),(True,True,True,False,True)]:cases.append((['--require-http','--require-semantics','--require-perf'],product,fault,http,sem,perf,all([product,fault,http,sem,perf])))
 cases.append((['--require-perf'],True,True,None,None,True,True))
 for index,(flags,product,fault,http,sem,perf,expected) in enumerate(cases):
  d=P(tmp)/str(index);d.mkdir()
  for name,complete in [('product.json',product),('real-opt-faults.json',fault),('http.json',http),('macos-semantics.json',sem),('perf-128.json',perf)]:
   if complete is not None:(d/name).write_text(json.dumps(dict(complete=complete)))
  r=subprocess.run([sys.executable,str(repo/'docs/DevDocs/assets/23b/entry-20261213/finalize-probe.py'),'--finalize',str(d),*flags],capture_output=True);v=json.loads((d/'verdict.json').read_text());assert (r.returncode==0)==bool(expected);assert v['product_complete']==product and v['real_opt_faults_complete']==fault and v['http_complete']==(http is True) and v['semantics_complete']==(sem is True) and v['perf_complete']==(perf is True) and v['perf_required']==('--require-perf' in flags) and not v['release_ready'];assert (d/'artifact-manifest.json').is_file();fixtures.append(dict(flags=flags,verdict=v,exit=r.returncode))
 d=P(tmp)/'initialize';env=os.environ.copy();env.update(GITHUB_REPOSITORY='fixture/local',GITHUB_RUN_ID='0');r=subprocess.run([sys.executable,str(repo/'docs/DevDocs/assets/23b/entry-20261213/finalize-probe.py'),'--initialize',str(d)],cwd=repo,env=env,capture_output=True);assert r.returncode==0 and (d/'run.json').is_file()
write=dict(scope='synthetic YAML/verdict fixtures, no macOS performance execution',yaml=True,fixtures=fixtures,legacy_initialize=True,passed=True,macos_executed=False);(checks/'contracts.json').write_text(json.dumps(write,indent=2)+'\n');print(str(len(fixtures))+' verdict fixtures + legacy initialize + YAML workflow contracts passed')
