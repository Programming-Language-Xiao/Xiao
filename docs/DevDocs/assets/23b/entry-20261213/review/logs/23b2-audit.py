"""Verify archived quick assertions, preserve previous review, record current review."""
import copy
import hashlib
import json
import pathlib
import subprocess

root=pathlib.Path(__file__).resolve().parents[7]
review=pathlib.Path(__file__).resolve().parents[1]
base=review.parent
head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()
assert head=='2c7fc8eb8f363d55c26e905e37d8da12b9a3cbcb'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
checks={}
for name in ['windows-23b2-quick2.json','windows-23b2-quick3.json','linux-23b2-quick2.json']:
    data=json.loads((base/name).read_text()); rows={r['case']:r for r in data['records']}
    assert data['scope']=='actual-xiao-build-cli' and data['complete'] is True and len(rows)==17
    for sample in ['control','denied','error']:
        plain=rows[sample+'-O0-plain']; obf=rows[sample+'-O0-fla']
        assert plain['exit']==obf['exit']==0 and obf['semantic_equal'] is True and obf['identity_readback'] is True
        assert all(plain[k]==obf[k] for k in ['stdout_hex','stderr_hex','runtime_exit'])
    first=rows['control-O0-fla']
    assert rows['seed-repeat']['cache_hit'] is True and rows['seed-repeat']['exe_sha256']==first['exe_sha256']
    for name2 in ['seed-2','seed-18446744073709551615']:
        assert rows[name2]['cache_hit'] is False and rows[name2]['exe_sha256']!=first['exe_sha256']
    assert rows['source-change']['cache_hit'] is False and rows['source-restored']['cache_hit'] is True
    for row in rows.values():
        if row['exit']:
            assert row['old_preserved'] and row['no_new_ir'] and row['no_new_success_cache']
    checks[name]={'sha256':sha(base/name),'assertions_consistent':True,'rows':17,'core_sha256':data['core_sha256'],'runtime_sha256':data['runtime_sha256']}
identity=json.loads((base/'linux-23b2-link-identity.json').read_text())
assert identity['before_count']==3 and identity['after_count']==2
assert all(x['input']['references'] for x in identity['native_inputs'] if x.get('argument') in ['-lgcc_s','-lm','-lc'])
checks['linux_identity']={'sha256':sha(base/'linux-23b2-link-identity.json'),'startup_counts':[3,2],'recursive_reference_records_present':True,'scope':'archived excerpt, not independently re-read original executable'}
inputs=['cli/ts/src/platform/native-libraries.ts','cli/ts/src/commands/index.ts','core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs','core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_text.rs','core/rust/crates/xiao-codegen-llvm/src/obfuscation/tools.rs','core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs','core/rust/crates/xiao-codegen-llvm/src/toolchain.rs','core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json','core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json','docs/DevDocs/assets/23b/entry-20261213/prepare-macos-product.py']
receipt={'head':head,'checks':checks,'source_digests':{p:sha(root/p) for p in inputs},'independent_tests':{'windows_codegen_obfuscation':{'passed':20,'ignored_child_fixtures':2,'log':'23b2-codegen.log'},'ts':{'passed':31,'assertions':273,'log':'23b2-ts.log'}},'independent_linker_reproduction':{'log':'23b2-link-search.log','pinned_lld':True,'actual_trace_selects_first_directory_archive':True,'binder_policy_selects_later_shared_object':True,'product_end_to_end_cache_mismatch_reproduced':False},'macos':{'run':'49217932087','head':head,'status':'pending','source':'central/user only','counted_as_pass':False}}
(review/'logs/23b2-verification.json').write_text(json.dumps(receipt,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
path=review/'review.json'; obj=json.loads(path.read_text(encoding='utf-8'))
assert obj['reviewed_head']!=head
snapshot=copy.deepcopy({k:v for k,v in obj.items() if k!='history'})
snapshot['record_committed_by']='b205e1de (previous independent report)'
obj.setdefault('history',[]).append(snapshot)
obj['reviewed_head']=head
obj['reviewed_commits']=['2c7fc8eb8f363d55c26e905e37d8da12b9a3cbcb']
obj['verdict']='restricted_handoff_to_23c'
obj['full_23b_acceptance']=False; obj['release_authorized']=False
for f in obj['findings']:
    if f['id']=='R2':
        f['status']='partially_closed'
        f['assessment']='Windows/Linux actual CLI FLA quick successes now evidenced; resolved direct inputs and startup brackets content-bound. Cannot close: script -l binder differs from pinned lld directory-priority semantics (R6), permissive TAPI prefix (R7), full cache/fault/macOS matrix missing.'
    elif f['id']=='R3':
        f['status']='partially_closed'
        f['assessment']='Trusted local acceptance unchanged. Newly executed rustc discovery/probe is not pinned by tool manifest; trust scope remains local. TAPI system dylib residual explicitly disclosed/approved in current user instruction, not full dynamic closure.'
    elif f['id'] in ['R4','R5']:
        f['status']='remains'
obj['findings'] += [
 {'id':'R6','status':'remains','severity':'high','type':'confirmed_link_resolution_semantic_mismatch','location':'obfuscation/inputs.rs::resolve_library; link_text.rs::visit','condition':'GNU script -lNAME with earlier directory archive and later directory shared library','minimal_repro':'review/logs/23b2-link-search.py uses pinned lld and harmless temporary files; trace selects A/libreview.a, binder global .so tier selects B/libreview.so','impact':'per-reference binding does not describe actual linker selection; recursive dependencies in the actually chosen alternative script need not be bound. Directory byte inventory mitigates direct file changes but does not repair recursive selection semantics.','reproduced_this_session':True,'product_cache_attack_reproduced':False,'blocks':['complete_R2_acceptance','full_23b_acceptance']},
 {'id':'R7','status':'remains','severity':'medium','type':'tapi_admission_validation_gap','location':'obfuscation/link_text.rs::visit','condition':'any input bytes begin with --- !tapi-tbd, regardless of host, extension, schema or install-name','minimal_repro':'static branch accepts --- !tapi-tbdNOT_A_SCHEMA followed by arbitrary text; bind does not invoke a TAPI parser','impact':'unvalidated text skips strict GNU grammar and is labelled system dylib residual. Actual linker may reject malformed text; successful non-TAPI publication not demonstrated.','blocks':['TAPI_boundary_acceptance','full_23b_acceptance']},
 {'id':'R8','status':'remains','severity':'medium','type':'unbounded_inventory_work','location':'obfuscation/inputs.rs::collect_directory; link_text.rs::visit','condition':'large/deep directory or large/repeatedly referenced script graph; symlink referenced directly may resolve outside roots','impact':'recursive hashing/read/parse has no deadline/byte/entry/depth budget for inventory and no global script-node budget; 300s deadline checked only after work, not an interruptible guarantee. symlink dirs are skipped from inventory; selected files are hashed separately.','blocks':['resource_boundary_acceptance']},
 {'id':'R9','status':'remains','severity':'low','type':'rustc_probe_parser_ambiguity','location':'cli/ts/src/platform/native-libraries.ts::parseNativeLibraries','condition':'first occurrence of native-static-libs: is inside unrelated text or there are multiple conflicting marker lines','impact':'unanchored find accepts first token-valid marker; no proof marker is canonical rustc note. Empty list and unsafe tokens reject. Trusted-local rustc mitigates risk; not arbitrary argv injection.','blocks':[]}
]
obj['current_cli_quick_evidence']=checks
obj['macos_new_run']=receipt['macos']
obj['independent_checks']='logs/23b2-verification.json'
obj['input_inventory']='logs/23b2-verification.json#source_digests'
obj['reassessment_tests']=receipt['independent_tests']
obj['not_covered']=[x for x in obj['not_covered'] if x!='successful complete build after R2 tightening']
obj['not_covered'] += ['full matrix/multipass/macOS on 2c7fc8eb','exact script binding vs actual linker search/default directories','validated TAPI schema/host/install-name admission','bounded recursive inventory and script processing']
path.write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(json.dumps({'head':head,'quick_assertions':'3 summaries consistent','statuses':{f['id']:f['status'] for f in obj['findings']},'verdict':obj['verdict']},ensure_ascii=False))
