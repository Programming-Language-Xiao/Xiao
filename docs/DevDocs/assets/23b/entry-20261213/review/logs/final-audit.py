import collections, copy, hashlib, json, pathlib, subprocess
root=pathlib.Path(__file__).resolve().parents[7]; review=pathlib.Path(__file__).resolve().parents[1]; base=review.parent; evidence=base/'macos-final-49233884665'
read=lambda p:json.loads(p.read_text(encoding='utf-8-sig'))
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(); code='9dfe8a677a90dae4c588245407e170173be9565c'
assert head=='9186704dce6932cbab617e32b39d52097c9c6a87'
receipt=read(evidence/'import-receipt.json'); checked=[]
for entry in receipt['files']:
 p=evidence/entry['path']; assert p.stat().st_size==entry['bytes'] and sha(p)==entry['sha256'],entry['path']; checked.append(entry['path'])
manifest=read(evidence/'artifact-manifest.json')
for entry in manifest:
 p=evidence/entry['path']; assert p.stat().st_size==entry['bytes'] and sha(p)==entry['sha256'],entry['path']
run=read(evidence/'run.json'); host=read(evidence/'host.json'); compiled=read(evidence/'compiled-macos-manifest.json'); startup=read(evidence/'startup-object-probe.json')
assert receipt['head']==run['GITHUB_SHA']==run['checkout_head']==code and str(receipt['run'])==run['GITHUB_RUN_ID']=='49233884665'
assert host['manifest_sha256']==sha(evidence/'compiled-macos-manifest.json')
assert compiled['link_inputs_before']==startup['link_inputs_before'] and compiled['link_inputs_after']==startup['link_inputs_after']==[]
assert startup['probes'][0]['exists'] and not any(p['exists'] for p in startup['probes'][1:])
def product(path, count):
 d=read(path); rows=d['records']; assert d['scope']=='actual-xiao-build-cli' and d['complete'] is True and len(rows)==count
 baselines={(r['case'].split('-O')[0],r['level']):r for r in rows if r['exit']==0 and not r['passes']}
 for r in rows:
  if r['exit']:
   assert r['old_preserved'] and r['no_new_ir'] and r['no_new_success_cache']
  elif r['passes']:
   assert r['identity_readback'] and r['semantic_equal']
   key=(r['case'].split('-O')[0],r['level']); b=baselines.get(key,baselines[('control',0)])
   assert all(r[k]==b[k] for k in ['stdout_hex','stderr_hex','runtime_exit'])
 lookup={r['case']:r for r in rows}; original=lookup['control-O0-fla']['exe_sha256']
 for name in ['seed-repeat','source-restored']: assert lookup[name]['cache_hit'] and lookup[name]['exe_sha256']==original
 for name in ['seed-2','seed-18446744073709551615','source-change']: assert not lookup[name]['cache_hit'] and lookup[name]['exe_sha256']!=original
 return {'rows':count,'distribution':dict(collections.Counter(r.get('code') or 'exit0' for r in rows)),'sha256':sha(path),'all_success_and_rejection_assertions_consistent':True,'core_sha256':d['core_sha256']}
checks={'macos':product(evidence/'product.json',107),'windows':product(base/'windows-darwin-lto-quick.json',17),'linux':product(base/'linux-darwin-lto-quick.json',17)}
assert checks['macos']['distribution']=={'X11-CLI-OBF-009':2,'exit0':44,'X11-CLI-OBF-008':49,'X11-CLI-OBF-007':10,'X11-CLI-OBF-002':1,'X11-CLI-OBF-003':1}
assert '30 passed; 0 failed; 2 ignored' in (evidence/'resource-tests.log').read_text()
result={'reviewed_head':head,'reviewed_code_head':code,'evidence_commit':head,'imported_files_verified':len(checked),'artifact_manifest_files_verified':len(manifest),'checks':checks,'startup':startup,'resource_tests':{'macos_passed':30,'ignored_child_fixtures':2,'windows_independent_passed':29,'windows_ignored':2},'remote_crosscheck':{'url':receipt['run_url'],'status':'Success','head_short':'9dfe8a6','artifact_name':receipt['artifact'],'public_artifact_digest':'sha256:5ebfbdf33f658042cc73a77166e3c4f76f39801cb2a127de9e43a335ddb6fcd4','zip_downloaded_or_digest_recomputed':False},'limits':['no original executable reread','no TAPI stub bytes imported','default Darwin plan is diagnostic two-command system linker plan, not actual normalized product argv','no full material/fault matrix or performance certification']}
(review/'logs/final-verification.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
p=review/'review.json'; obj=read(p); assert obj['reviewed_head']=='7008ecc901792957c2778c97235a716113fd9f2c'
obj.setdefault('history',[]).append(copy.deepcopy({k:v for k,v in obj.items() if k!='history'}))
obj.update(reviewed_head=head,reviewed_code_head=code,evidence_commit=head,reviewed_commits=['1eb60fcc8a008c294c1c2c9e692e53194d8865c9',code,head],verdict='restricted_handoff_to_23c',full_23b_acceptance=False,release_authorized=False)
for f in obj['findings']:
 if f['id']=='R2':f.update(status='partially_closed',assessment='Three-platform limited real CLI evidence now includes final macOS code; direct/search/startup content binding verified in scope. Complete dependency/material cache and accepted-identity product fault matrices still missing.')
 if f['id']=='R7':f.update(status='partially_closed',assessment='Real SDK TAPI inputs pass current structural checks and final product linking on macOS. Constructed invalid schema acceptance and unbound system dylib residual remain; not a full TAPI schema/closure proof.')
 if f['id']=='R8':f.update(status='partially_closed',assessment='Final macOS inventory workload and 30 resource tests pass; bounded inventory proved usable for this host. Whole-input Vec, repeated reject_native read, parser memory amplification and cooperative deadline remain unclosed.')
 if f['id'] in ['R4','R5']:f['status']='remains'
for f in obj.get('new_findings',[]):
 if f['id']=='R10':f.update(status='closed',assessment='Budget::node now propagated directly; exact OBF-007/identity-resource-budget assertions for zero-node and expired deadline independently rerun and pass.',current_blocks=[])
obj['finding_statuses']={f['id']:f['status'] for f in obj['findings']+obj.get('new_findings',[])}
obj['macos_new_run']={'run':'49233884665','code_head':code,'status':'success','jobs':receipt['jobs'],'counted_as_limited_product_pass':True,'release_ready':False}
obj['final_evidence_checks']=checks; obj['independent_checks']='logs/final-verification.json'; obj['input_inventory']='logs/final-verification.json'; obj['reassessment_tests']={'windows_codegen_obfuscation':{'passed':29,'ignored':2,'log':'logs/final-codegen.log'},'macos_archived_resource_tests':{'passed':30,'ignored':2}}
obj['not_covered']=[x for x in obj['not_covered'] if x not in ['macOS 7008 real CLI and startup-object probe','macOS 7008 real CLI and startup-object probe','macOS 7008 real CLI and startup-object probe']]
obj['not_covered'] += ['whole-compiler RSS/identity parsing amplification bound','full material-change cache and accepted-identity end-to-end faults','strict TAPI schema and system dylib content closure']
p.write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(json.dumps({'files':len(checked),'artifact_files':len(manifest),'checks':checks,'statuses':obj['finding_statuses']},ensure_ascii=False))
