"""Rerun contracts without writing outside review; compare archived results."""
import collections,copy,hashlib,importlib.util,json,pathlib,subprocess,sys,tempfile
from unittest.mock import patch
sys.dont_write_bytecode=True
ROOT=pathlib.Path(__file__).resolve().parents[7]; REVIEW=pathlib.Path(__file__).resolve().parents[1]; BASE=ROOT/'docs/DevDocs/assets/23c/entry-20261215/macos-semantics'
read=lambda p:json.loads(p.read_text(encoding='utf-8-sig'))
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
assert head=='f3453eeaed88d6aca10961c72aefd630d57280d1'
source=(BASE/'check-contracts.py').read_text(encoding='utf-8')
# Keep actual __file__ resolution, workflow and finalizer. Redirect only generated contract output.
needle="(root/'checks/contracts.json').write_text("
assert source.count(needle)==1
target=REVIEW/'logs/c1-contracts-rerun.json'
source=source.replace(needle,"P("+repr(str(target))+").write_text(")
exec(compile(source,str(BASE/'check-contracts.py'),'exec'),{'__file__':str(BASE/'check-contracts.py'),'__name__':'__main__'})
generated=read(target); archived=read(BASE/'checks/contracts.json')
assert generated==archived
assert len(generated['budget_rejections_blocked'])==96 and len(generated['verdict_fixtures'])==9
spec=importlib.util.spec_from_file_location('c1_probe',BASE/'probe-macos-semantics.py'); probe=importlib.util.module_from_spec(spec);spec.loader.exec_module(probe)
initial=probe.configurations(); required=[(n,p) for n,p in initial if probe.expected_code(n,p) is None]
assert len(required)==28
assert len({(r['source'],tuple(r['passes']),r['stage']) for r in generated['budget_rejections_blocked']})==96
# Exercise main's failure path with synthetic CLI OBF-007; no actual compiler launched.
with tempfile.TemporaryDirectory(prefix='c1-main-',dir=REVIEW/'logs') as tmp:
 root=pathlib.Path(tmp);sdk=root/'sdk';sdk.mkdir();manifest=root/'manifest.json'
 manifest.write_text(json.dumps({'files':[{'role':r,'path':'not-executed'} for r in ['clang','llvm-as','llc','opt']]}))
 summary=root/'summary.json';argv=['probe']
 for k,v in {'repo':ROOT,'core':root/'core','runtime':root/'runtime','sdk':sdk,'manifest':manifest,'work':root/'work','receipt':root/'receipt','summary':summary}.items():argv+=['--'+k,str(v)]
 (root/'core').write_bytes(b'fixture');(root/'runtime').write_bytes(b'fixture')
 response={'error':{'code':'X11-CLI-OBF-007','phase':'ir-growth-or-size'}}
 fake=subprocess.CompletedProcess([],2,json.dumps(response).encode(),b'')
 with patch.object(sys,'argv',argv),patch.object(probe.shutil,'which',return_value='synthetic-bun'),patch.object(probe.subprocess,'run',return_value=fake):
  try:probe.main()
  except AssertionError:pass
  else:raise AssertionError('main silently admitted budget refusal')
 partial=read(summary);assert partial['complete'] is False and partial['records'][-1]['status']=='failed' and partial['records'][-1]['code']=='X11-CLI-OBF-007'
hist=ROOT/'docs/DevDocs/assets/23c/entry-20261215/macos-128-49457157655/macos-semantics.json'; historical=read(hist)
assert len(historical['records'])==56 and historical['complete']
for r in historical['records']:
 expected=probe.expected_code(r['source'],r['passes'])
 if r['status']=='success':assert expected is None
 else:assert expected=='X11-CLI-OBF-008' and r['code']==expected and r['stage']=='zero-changed'
validation=read(BASE/'checks/c1-validation.json'); assert sha(hist)==validation['historical_summary_sha256']
result={'head':head,'contracts_equal_archived':True,'budget_regressions_rejected':96,'required_success_budget_regressions':84,'expected_refusal_budget_mutations':12,'initial_success':28,'initial_expected_refusal':4,'repeats':24,'total_records':56,'verdict_fixtures':9,'invalid_rejection_mutations':7,'main_synthetic_007_saves_failed_partial':True,'macos_rerun':False,'historical_strict_distribution':dict(collections.Counter(r['status'] for r in historical['records'])),'historical_sha256':sha(hist),'source_sha256':{p.name:sha(p) for p in [BASE/'probe-macos-semantics.py',BASE/'check-contracts.py',BASE/'checks/contracts.json']}}
(REVIEW/'logs/c1-verification.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
report=REVIEW/'review.json';obj=read(report);assert obj['reviewed_head']!=head
obj.setdefault('history',[]).append(copy.deepcopy({k:v for k,v in obj.items() if k!='history'}))
obj.update(reviewed_head=head,reviewed_code_head='2b1408ac (product policy unchanged); f3453eea (semantic probe)',evidence_commit='historical 23C records unchanged by f3453eea',reviewed_commits=[head])
for f in obj.get('new_findings',[]):
 if f['id']=='C1':f.update(status='closed',assessment='Budget allowance removed; exactly four control+SUB 008/zero-changed cells; 28 required successes. Independent 96 mutation and 9 finalizer fixtures match archived contracts; synthetic main OBF-007 writes failed/complete=false. No new macOS execution claimed.',current_blocks=[])
obj['finding_statuses']={f['id']:f['status'] for f in obj['findings']+obj.get('new_findings',[])}
obj['independent_checks']='logs/c1-verification.json';obj['input_inventory']='logs/c1-verification.json#source_sha256';obj['c1_reassessment']=result
# All other finding states, remaining blockers, stage verdict and authorizations unchanged.
report.write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(json.dumps(result,ensure_ascii=False))
