"""Record independent reassessment; mutate only review report/logs, not acceptance."""
import hashlib
import json
import pathlib
import subprocess

root = pathlib.Path(__file__).resolve().parents[7]
review = pathlib.Path(__file__).resolve().parents[1]
base = review.parent
head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
assert head == 'cf32c3ddf38f1a3ad0983389777fa5b0ffab610c'
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
acceptance = review / 'r3-acceptance.json'
assert acceptance.read_bytes() == subprocess.check_output(['git','show','HEAD:'+acceptance.relative_to(root).as_posix()],cwd=root)
paths = [
    'core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs',
    'core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs',
    'core/rust/crates/xiao-codegen-llvm/src/obfuscation/tools.rs',
    'core/rust/crates/xiao-codegen-llvm/src/obfuscation/tests.rs',
    'core/rust/crates/xiao-codegen-llvm/src/obfuscation/process.rs',
    'core/rust/crates/xiao-codegen-llvm/src/toolchain.rs',
    'core/rust/crates/xiao-codegen-llvm/src/build.rs',
    'core/rust/crates/xiao-driver/src/protocol/build.rs',
    'cli/ts/src/commands/parser.ts',
    'cli/ts/src/commands/index.ts',
]
for name in ['review-fixes.md','review-fixes-validation.json','r3-acceptance-validation.json','review/r3-acceptance.json']:
    paths.append((base/name).relative_to(root).as_posix())
for file in sorted((base/'budget-fixture-fix').glob('*')):
    if file.is_file():
        paths.append(file.relative_to(root).as_posix())
receipt = {
    'reviewed_head': head,
    'baseline': 'dc030c73de1c7fe6f48a68c5eb88188da77d92ff',
    'commits': ['a5a4054d506ec3c5fdd9948d52a6df3341070cc5',head],
    'acceptance_matches_committed_bytes': True,
    'files': [{'path':p,'sha256':sha(root/p)} for p in paths],
    'independent_tests': {
        'codegen_lib': {'passed':78,'failed':0,'ignored_child_process_fixtures':2,'log':'reassessment-codegen.log'},
        'driver_obfuscation': {'passed':4,'failed':0,'log':'reassessment-driver.log'},
        'cli_parser_and_commands': {'passed':29,'failed':0,'assertions':254,'log':'reassessment-cli.log'},
    },
    'limitations':['no new successful obfuscated full build','no actual public NativeBuild auxiliary-output injection; helper test plus static public call graph','no three-platform link trace or full material cache matrix','unified OBF-007 assertion does not independently distinguish memory from timeout','no independent remote macOS status retrieval'],
    'macos_new_run':{'id':'49198516881','status':'in_progress','source':'user/central report only','counted_as_pass':False},
}
for key in ['codegen_lib','driver_obfuscation','cli_parser_and_commands']:
    log = review/'logs'/receipt['independent_tests'][key]['log']
    receipt['independent_tests'][key]['sha256'] = sha(log)
    assert '0 failed' in log.read_text(encoding='utf-8-sig') or '0 fail' in log.read_text(encoding='utf-8-sig')
(review/'logs/reassessment.json').write_text(json.dumps(receipt,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
path = review/'review.json'
obj = json.loads(path.read_text(encoding='utf-8-sig'))
assert obj['reviewed_head'] == receipt['baseline'], 'only run once against original report'
obj['history'] = [{
    'reviewed_head':obj['reviewed_head'],
    'verdict':obj['verdict'],
    'full_23b_acceptance':obj['full_23b_acceptance'],
    'release_authorized':obj['release_authorized'],
    'finding_records':obj['findings'],
    'concurrent_external_changes_at_finish':obj.pop('concurrent_external_changes_at_finish'),
    'independent_checks':obj['independent_checks'],
    'input_inventory':obj['input_inventory'],
    'not_covered':obj['not_covered'],
}]
# Deep-copy historical finding data before appending current assessments.
obj['findings'] = json.loads(json.dumps(obj['findings']))
obj['reviewed_head'] = head
obj['reviewed_commits'] = receipt['commits']
obj['verdict'] = 'restricted_handoff_to_23c'
obj['full_23b_acceptance'] = False
obj['release_authorized'] = False
assessments = {
 'R1': {'status':'closed','assessment':'Three-layer OBF-009 pre-tool rejection; post-publication auxiliary write removed. Invalid IR/config may fail earlier; no tool/publish fallback. Backend test covers helper, public call graph checked statically.','current_blocks':[]},
 'R2': {'status':'partially_closed','assessment':'Resolved unique actual files are hashed and passed as absolute arguments; explicit SDK/CRT inventory bound; implicit defaults disabled only for obfuscation. Successful current full build, actual argv/content/cache and complete boundary matrix remain unverified; Unix manifest lacks explicit search roots.','residual_severity':'high','current_blocks':['full_23b_acceptance','complete_cache_and_release_acceptance']},
 'R3': {'status':'partially_closed','assessment':'Acceptance consistent with implementation under trusted local assumption only; remains high technical TOCTOU risk. Policy fields enter identity/key; best-effort proof/hash checks retained. No technical local-versus-remote admission detector.','acceptance':'r3-acceptance.json','accepted_by':'星崽（发布责任人，经本会话转达）','acceptance_verified_not_cosigned':True,'residual_severity':'high','current_blocks':['untrusted_remote_multitenant_deployment','unconditional_distribution_security_acceptance']},
 'R4': {'status':'remains','assessment':'No new complete accepted-identity product fault or material cache matrix; historical successes do not validate tightened current pipeline.','current_blocks':['full_23b_acceptance']},
 'R5': {'status':'remains','assessment':'236/282 unproven, provenance signoffs 0/282; R3 acceptance does not extend provenance or release authorization.','current_blocks':['release_pending_final_source_review']},
}
for f in obj['findings']:
    f['original_fields_basis'] = receipt['baseline']
    f.update(assessments[f['id']])
obj['platform_matrix_basis'] = 'Historical pre-remediation evidence only; not newly validated on cf32c3dd'
obj['not_covered'] = [x for x in obj['not_covered'] if x != 'auxiliary-output failure runtime reproduction']
obj['not_covered'] += ['successful complete build after R2 tightening','actual resolved argv/content/cache identity end-to-end matrix','independent macOS budget fixture memory-path result']
obj['independent_checks'] = 'logs/reassessment.json'
obj['input_inventory'] = 'logs/reassessment.json#files'
obj['reassessment_tests'] = receipt['independent_tests']
obj['macos_new_run'] = receipt['macos_new_run']
obj['budget_fixture_review'] = {'commit':head,'status':'minimal_test_only_residency_change','limit_or_assertion_or_exit_code_changed':False,'windows_budget_test_passed':True,'macos_pass_claimed':False,'caveat':'OBF-007 assertion combines timeout and memory; per-platform memory-path evidence still needed'}
path.write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(json.dumps({'head':head,'statuses':{f['id']:f['status'] for f in obj['findings']},'verdict':obj['verdict'],'acceptance_unchanged':True},ensure_ascii=False))
