import copy,hashlib,json,pathlib,re,subprocess
ROOT=pathlib.Path(__file__).resolve().parents[6]; REVIEW=pathlib.Path(__file__).resolve().parents[1]; BASE=REVIEW.parent/'entry-20261216'
read=lambda p:json.loads(p.read_text(encoding='utf-8-sig'))
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip();assert head=='6ba42d2a38f33394265a0ee1f5d3288913551995'
result={'head':head,'code_head':'0a174359a5b0716c19bec32f539db7a6a95e01c6','imports':{}}
for name in ['macos-arm64-49631192193','macos-intel-49617170057']:
 folder=BASE/name;receipt=read(folder/'import-receipt.json') if (folder/'import-receipt.json').exists() else {'head':'84f94469','files':[]}; count=0
 for e in receipt['files']:
  p=folder/e['path'];assert sha(p)==e['sha256'] and p.stat().st_size==e['bytes'],str(p); count+=1
 summary=read(folder/'summary.json'); stages={k:v for k,v in summary.items() if isinstance(v,dict) and 'status' in v}
 if 'arm64' in name:
  assert all(v['status']=='passed' for v in stages.values()) and result['code_head'] in (folder/'current-revision.log').read_text() and '91fb71a4cda32d7a93b1ba9e3ba34eb6e22e212d' in (folder/'old-revision.log').read_text()
  for test in ['native_hooks_execution','native_module_hooks','native_inline_and_overflow','native_call_transparency','native_default_off_baseline']:
   text=(folder/(test+'.log')).read_text(encoding='utf-8');assert f'test {test} ...' in text and '1 passed; 0 failed; 0 ignored' in text
  for family in ['scalar','table']:
   assert summary['native_baseline_sha256'][family+'.ll']==summary['native_baseline_sha256'][family+'.current.ll']
 else:assert summary['native']['status']=='not_run'
 result['imports'][name]={'files_verified':count,'stages':stages,'head':receipt['head'],'summary_sha256':sha(folder/'summary.json')}
ci=read(REVIEW/'logs/25-3-ci-list.json');result['ci_at_query']=[r for r in ci if r['headSha'] in [head,result['code_head']]]
result['local_test']={'name':'hook_roots_follow_object_format_and_preserve_unmarked_arguments','passed':1,'log':'25-3-root-test.log'}
result['baseline_scope']={'frontend_archive':'strict bytes vs old 91fb71a4 fresh macOS capture','native_ir_identity':'strict bytes vs old generator','native_object_exe':'old LLVM rebuilt with current toolchain and compared via existing path-normalizing comparator; not proof raw whole-file equal'}
result['limitations']=['Intel native not_run','No raw imported native baseline binaries or comparator reports','Current workspace CI in progress at query; no final conclusion claimed','No fresh macOS CI rerun by reviewer']
(REVIEW/'logs/25-3-verification.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
p=REVIEW/'review.json';obj=read(p);assert obj['reviewed_head']!=head
obj.setdefault('history',[]).append(copy.deepcopy({k:v for k,v in obj.items() if k!='history'}))
obj.update(reviewed_head=head,reviewed_code_head=result['code_head'],date='2026-12-16',verdict='accept_limited',limited_windows_wsl_technical_acceptance=True,full_25_acceptance=False,merge_recommendation='may merge in documented Windows x64/Linux x64/macOS arm64 draft scope after required current-head CI passes; do not claim Intel native or raw native byte equivalence',release_authorized=False)
for f in obj['findings']:
 if f['id']=='F25-01':f.update(status='closed_for_macos_arm64',assessment='Dedicated arm64 actual native 5/5 plus frontend/VM/archive/repeat baseline evidenced; Intel native remains outside accepted scope.',blocks_full_acceptance=False)
 if f['id']=='F25-02':f.update(status='closed',assessment='Explicit macOS baseline env points to fresh old-commit capture; no Linux baseline reuse. Native binary comparison remains normalized, separately disclosed.',blocks_full_acceptance=False)
obj['findings'].append({'id':'F25-04','severity':'low','status':'remains','category':'native_byte_evidence_scope','location':'label_fhook_native.rs::native_default_off_baseline; reproducible.rs::compare_artifact_bytes','condition':'claiming native Mach-O raw whole-file bytes unchanged based on test pass','impact':'existing comparator removes absolute-path byte ranges; old emitted IR is recompiled with current toolchain, not compared to saved old executable bytes','minimal_repro':'inspect remove_absolute_path_ranges in compare_artifact_bytes; raw object/EXE SHA equality not asserted','blocks_full_acceptance':False,'blocks_raw_byte_claim':True})
obj['platform_acceptance']={'windows_x64':'limited accepted (prior local evidence)','linux_x64':'limited accepted (prior WSL evidence)','macos_arm64':'limited accepted (dedicated run49631192193)','macos_x86_64':'frontend/VM/archive/baseline partial; native not_run'}
obj['current_ci']=result['ci_at_query'];obj['independent_checks']='logs/25-3-verification.json';obj['evidence']='logs/25-3-verification.json'
obj['not_covered']=['Intel macOS native hooks and native baseline','Raw whole-file native object/EXE equality without comparator normalization','Current HEAD workspace final CI result (in progress at query)','All diagnostic/left-value/async/callback edge shapes and large contention/performance','Independent old binary/executable artifact reread and full CI log replay']
obj['macos_review']=result
p.write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n',encoding='utf-8');print(json.dumps({'head':head,'imports':{k:v['files_verified'] for k,v in result['imports'].items()},'verdict':obj['verdict']},ensure_ascii=False))
