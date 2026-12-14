import copy, hashlib, json, pathlib, subprocess
root=pathlib.Path(__file__).resolve().parents[7]; review=pathlib.Path(__file__).resolve().parents[1]; base=review.parent
head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(); assert head=='7008ecc901792957c2778c97235a716113fd9f2c'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
checks={}
for name in ['windows-link-plan-fix-quick.json','linux-link-plan-fix-quick.json']:
 d=json.loads((base/name).read_text()); rows={r['case']:r for r in d['records']}; assert d['complete'] is True and d['scope']=='actual-xiao-build-cli' and len(rows)==17
 for s in ['control','denied','error']:
  a,b=rows[s+'-O0-plain'],rows[s+'-O0-fla']; assert b['exit']==0 and b['semantic_equal'] is True and b['identity_readback'] is True and [a[k] for k in ['stdout_hex','stderr_hex','runtime_exit']]==[b[k] for k in ['stdout_hex','stderr_hex','runtime_exit']]
 assert rows['seed-repeat']['cache_hit'] and rows['source-restored']['cache_hit'] and not rows['seed-2']['cache_hit'] and not rows['seed-18446744073709551615']['cache_hit']
 assert all(r['old_preserved'] and r['no_new_ir'] and r['no_new_success_cache'] for r in rows.values() if r['exit'])
 checks[name]={'sha256':sha(base/name),'rows':17,'complete':True,'three_sample_fla':True,'seed_cache_assertions':True}
checks['lld_trace']={'sha256':sha(base/'link-plan-fix-lld-trace.log'),'binder_and_lld_select_first_directory_archive':True,'ignored_by_default':True}
checks['debug_budget']={n:json.loads((base/n).read_text())['complete'] is False for n in ['windows-link-plan-fix-debug-budget.json','linux-link-plan-fix-debug-budget.json']}
obj=json.loads((review/'review.json').read_text(encoding='utf-8')); old=copy.deepcopy(obj); obj.setdefault('history',[]).append(old)
obj['reviewed_head']=head; obj['reviewed_commits']=['7008ecc901792957c2778c97235a716113fd9f2c','733d4855']; obj['verdict']='restricted_handoff_to_23c'; obj['full_23b_acceptance']=False; obj['release_authorized']=False
for f in obj['findings']:
 if f['id']=='R2': f.update(status='partially_closed',assessment='Direct library and script selection now follows manifest directory order and fixed lld trace; final quick succeeds. Full R2 remains blocked by absolute script references outside manifest roots, TAPI/system residual, complete material/fault matrix and macOS.',current_blocks=['full_23b_acceptance','complete_dependency_closure'])
 elif f['id']=='R3': f.update(status='partially_closed',assessment='Trusted-local acceptance unchanged; path proof is best effort and rustc probe is not itself pinned by the observer manifest. No unconditional distribution claim.')
 elif f['id']=='R4': f.update(status='remains')
 elif f['id']=='R5': f.update(status='remains')
for f in obj['findings']:
 if f['id']=='R6': f['status']='closed'; f['assessment']='Per-directory resolver, fixed lld trace and link-plan normalization now agree; search roots are reintroduced only from manifest and actual linker is fixed.'
 if f['id']=='R7': f['status']='partially_closed'; f['assessment']='Prefix bypass closed: UTF-8/NUL/size/exact marker/version/absolute dylib checks added. This is structural validation, not full Apple TAPI schema or real SDK validation; macOS pending.'
 if f['id']=='R8': f['status']='partially_closed'; f['assessment']='Streaming hashes, shared deadline, node/depth/byte bounds, cycle and special-file checks added. 2 GiB inventory and 512 MiB input budgets are separate from 64 MiB IR/300s build limits; ignored fixed-lld test is separately rerunnable. Deep inventory still materializes JSON entries and symlink/reference policy is conservative rather than full closure.'
 if f['id']=='R9': f['status']='closed'; f['assessment']='Exactly one anchored canonical note, token whitelist, cleaned errors and temporary cleanup; rustc version text enters identity. Rustc binary provenance remains outside observer manifest.'
obj['current_7008_checks']=checks; obj['macos_new_run']={'run':'49229234999','head':head,'status':'pending','counted_as_pass':False,'source':'central/user only'}; obj['independent_checks']='logs/7008-verification.json'; obj['input_inventory']='logs/7008-verification.json#inputs'; obj['reassessment_tests']={'codegen':{'passed':27,'ignored':2,'log':'7008-codegen.log'},'typescript':{'passed':31,'assertions':275,'log':'7008-ts.log'}}
obj['new_findings']=[{'id':'R10','severity':'medium','status':'remains','type':'identity_budget_diagnostic_loss','condition':'collect_directory maps Budget::node failure through io::Error to OBF-003/link-directory-read','impact':'entry-count/deadline exhaustion during enumeration loses the promised OBF-007 budget diagnostic; build still fails closed','blocks':['budget_error_semantics_acceptance']}]
obj['not_covered']=[x for x in obj['not_covered'] if x!='exact script binding vs actual linker search/default directories']+['full Apple TAPI schema/SDK validation','absolute script references constrained to manifest roots','all-material cache/fault matrix after link-plan change','macOS 7008 real CLI and startup-object probe','formal performance threshold and complete dependency/license closure']
(review/'logs/7008-verification.json').write_text(json.dumps({'head':head,'checks':checks,'inputs':{p:sha(root/p) for p in ['core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_plan.rs','core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_text.rs','core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs','cli/ts/src/platform/native-libraries.ts']},'tests':obj['reassessment_tests'],'macos':obj['macos_new_run']},ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
obj['independent_checks']='logs/7008-verification.json'; (review/'review.json').write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n',encoding='utf-8'); print(json.dumps({'head':head,'verdict':obj['verdict'],'statuses':{f['id']:f['status'] for f in obj['findings']}}))
