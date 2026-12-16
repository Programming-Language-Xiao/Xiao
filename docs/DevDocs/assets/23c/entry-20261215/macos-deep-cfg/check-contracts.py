"""Synthetic local contracts only; never macOS execution evidence."""
import collections, gzip, hashlib, importlib.util, json, pathlib, re, shutil, subprocess, sys, tempfile
import yaml
P = pathlib.Path
root = P(__file__).resolve().parent
repo = root.parents[5]
checks = root / 'checks'
checks.mkdir(exist_ok=True)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def load_module(name, filename):
    spec = importlib.util.spec_from_file_location(name, root / filename)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


probe = load_module('deep_probe', 'probe-macos-deep-cfg.py')
verify = load_module('deep_verify', 'verify-macos-deep-cfg.py')

# Workflow YAML contract (current workflow is workflow_dispatch-only; the
# temporary push trigger was removed in 47a90d5b and is kept only as history).
workflow_path = repo / '.github/workflows/ollvm-macos-deep-cfg.yml'
workflow = yaml.load(workflow_path.read_text(encoding='utf-8'), Loader=yaml.BaseLoader)
def validate_workflow_contract(candidate):
    on = candidate.get('on')
    assert isinstance(on, dict), ('workflow triggers must be a mapping', on)
    assert set(on) == {'workflow_dispatch'}, ('workflow must be workflow_dispatch-only', sorted(on))
    assert on['workflow_dispatch'] in (None, ''), on['workflow_dispatch']
    assert candidate['permissions'] == {'contents': 'read'}
    assert candidate['concurrency']['group'] == 'ollvm-macos-deep-cfg-${{ github.ref }}'
    assert candidate['concurrency']['cancel-in-progress'] == 'false'
    job = candidate['jobs']['macos-deep-cfg-arm64']
    assert job['runs-on'] == 'macos-15' and int(job['timeout-minutes']) <= 120
    assert job['env'] == {'CARGO_BUILD_JOBS': '2', 'CARGO_INCREMENTAL': '0'}
    steps = job['steps']
    by_id = {step['id']: step for step in steps if 'id' in step}
    assert set(by_id) == {'prepare', 'build', 'probe', 'verify'}
    assert 'prepare-macos-product.py' in by_id['prepare']['run']
    assert 'cmp "$OBF_RECEIPT/compiled-macos-manifest.json"' in by_id['prepare']['run']
    for token in ['xiao-core', 'xiao-runtime --lib', 'libxiao_runtime.a']:
        assert token in by_id['build']['run'], token
    assert by_id['build']['env']['CARGO_TARGET_DIR'] == '${{ env.DEEP_TARGET }}'
    for token in ['probe-macos-deep-cfg.py', '--work "$DEEP_WORK"', '--receipt "$DEEP_RECEIPT/probe"',
                  '--summary "$DEEP_RECEIPT/macos-deep-cfg.json"']:
        assert token in by_id['probe']['run'], token
    for token in ['verify-macos-deep-cfg.py', '--receipt "$DEEP_RECEIPT"', '--output "$DEEP_RECEIPT/verification.json"']:
        assert token in by_id['verify']['run'], token
    finalize = next(step for step in steps if step.get('name') == 'Collect bounded receipt and reject secrets or oversize files')
    assert finalize['if'] == 'always()' and 'finalize-macos-deep-cfg.py' in finalize['run']
    upload = next(step for step in steps if str(step.get('uses', '')).startswith('actions/upload-artifact@'))
    assert upload['if'] == 'always()' and upload['with']['name'] == 'ollvm-macos-deep-cfg-${{ github.run_id }}-${{ github.run_attempt }}'
    assert upload['with']['path'] == '${{ env.DEEP_RECEIPT }}'
    assert upload['with']['if-no-files-found'] == 'error' and upload['with']['retention-days'] == '30'
    referenced = sorted(set(re.findall(r'docs/DevDocs/[A-Za-z0-9_./-]+\.py', '\n'.join(step.get('run', '') for step in steps))))
    assert referenced
    for path in referenced + ['core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json']:
        assert (repo / path).is_file(), path
    return dict(steps=steps, upload=upload, referenced=referenced)

workflow_contract = validate_workflow_contract(workflow)
steps = workflow_contract['steps']
upload = workflow_contract['upload']
referenced = workflow_contract['referenced']
workflow_negative_cases = []
for label, mutated in [
    ('missing-workflow-dispatch', dict(workflow, on={})),
    ('push-trigger-present', dict(workflow, on={'workflow_dispatch': '', 'push': {'branches': ['codex/23a-ollvm-probe']}})),
    ('push-only-trigger', dict(workflow, on={'push': {'branches': ['codex/23a-ollvm-probe']}})),
    ('extra-schedule-trigger', dict(workflow, on={'workflow_dispatch': '', 'schedule': [{'cron': '0 0 * * *'}]})),
]:
    try:
        validate_workflow_contract(mutated)
    except AssertionError:
        pass
    else:
        raise AssertionError(('invalid workflow admitted', label))
    workflow_negative_cases.append(label)
checks.joinpath('workflow-contract.log').write_text(
    'on ' + json.dumps(workflow['on']) + '\n'
    'trigger dispatch-only (temporary push removed in 47a90d5b; historical log: workflow-contract-push-era.log)\n'
    'runs-on macos-15 timeout 120 steps ' + str(len(steps)) + '\n'
    'uploads ' + json.dumps([upload['with']['name']]) + '\n'
    'referenced paths exist ' + str(len(referenced) + 1) + '\n'
    'workflow negative cases rejected: ' + ', '.join(workflow_negative_cases) + '\n'
    'workflow contract ok\nexit=0\n', encoding='utf-8')

# Probe/verify constants and rejection contracts
assert probe.POLICY == verify.POLICY == '23c-128x-64MiB-300s-1GiB-v1'
assert probe.ALLOWED_REJECTIONS == verify.ALLOWED_REJECTIONS == {
    'X11-CLI-OBF-007': ['ir-growth-or-size'],
    'X11-CLI-OBF-008': ['zero-changed'],
}
FROZEN_OUTCOMES = {
    'wide-16': dict(status='success', repeat=True, code=None, stage=None),
    'deep-8': dict(status='success', repeat=True, code=None, stage=None),
    'deep-24': dict(status='success', repeat=True, code=None, stage=None),
    'nested-loops': dict(status='rejected', repeat=False, code='X11-CLI-OBF-008', stage='zero-changed'),
    'condition-empty': dict(status='rejected', repeat=False, code='X11-CLI-OBF-007', stage='ir-growth-or-size'),
}
assert probe.EXPECTED_OUTCOMES == verify.EXPECTED_OUTCOMES == FROZEN_OUTCOMES
assert len(probe.SAMPLES) == len(verify.EXPECTED_SAMPLES) == 5
for sample, expected in zip(probe.SAMPLES, verify.EXPECTED_SAMPLES):
    data = (root / 'sources' / (sample['name'] + '.xiao')).read_bytes()
    assert sample['name'] == expected['name'] and sample['sha256'] == expected['sha256']
    assert sample['bytes'] == expected['bytes'] == len(data) and sample['sha256'] == sha(data)
    assert sample['stdout'] == expected['stdout']
assert {sample['name'] for sample in probe.SAMPLES} == set(FROZEN_OUTCOMES)

base = dict(case='fixture', repeat=False, exit=2, code='X11-CLI-OBF-007', stage='ir-growth-or-size', status='rejected',
            old_preserved=True, no_new_ir=True, no_success_cache=True,
            old_exe_sha256=sha(probe.OLD_SENTINEL),
            cache_entries_before=[], cache_entries_after=[], orphans=[], harness_timeout=False)
probe.validate_rejection(base)
verify.validate_rejection(base)
accepted = 0
for code, stages in probe.ALLOWED_REJECTIONS.items():
    for stage in stages:
        row = dict(base, code=code, stage=stage)
        probe.validate_rejection(row)
        verify.validate_rejection(row)
        accepted += 1
assert accepted == 2
blocked = []
for label, patch in [
    ('old_preserved', dict(old_preserved=False)),
    ('no_new_ir', dict(no_new_ir=False)),
    ('no_success_cache', dict(no_success_cache=False)),
    ('repeat', dict(repeat=True)),
    ('code-x11-cli-obf-002', dict(code='X11-CLI-OBF-002')),
    ('stage-backend-or-link', dict(stage='backend-or-link')),
    ('stage-time-or-memory-budget', dict(stage='time-or-memory-budget')),
    ('stage-memory-budget', dict(stage='memory-budget')),
    ('stage-pass-budget-throttled', dict(stage='pass-budget-throttled')),
    ('stage-input-ir-size', dict(stage='input-ir-size')),
    ('stage-unsupported-skip', dict(stage='unsupported-skip')),
    ('code-008-with-007-stage', dict(code='X11-CLI-OBF-008')),
    ('orphans', dict(orphans=[dict(pid=1)])),
    ('harness_timeout', dict(harness_timeout=True)),
    ('cache_entries_after', dict(cache_entries_after=['x'])),
]:
    bad = dict(base, **patch)
    for validator in [probe.validate_rejection, verify.validate_rejection]:
        try:
            validator(bad)
        except AssertionError:
            pass
        else:
            raise AssertionError((validator.__name__, 'admitted invalid rejection', label))
    blocked.append(label)

# Probe self-check and non-Darwin guard
with tempfile.TemporaryDirectory(prefix='23c-deep-contracts-') as td:
    tmp = P(td)
    self_check = tmp / 'probe-self-check.json'
    run = subprocess.run([sys.executable, str(root / 'probe-macos-deep-cfg.py'), '--self-check',
                          '--self-check-output', str(self_check)], capture_output=True, text=True)
    assert run.returncode == 0 and json.loads(self_check.read_text())['self_check'] is True, run.stderr
    guard = dict(host=sys.platform + '/' + __import__('platform').machine(), tested=sys.platform != 'darwin')
    if sys.platform != 'darwin':
        run = subprocess.run([sys.executable, str(root / 'probe-macos-deep-cfg.py')],
                             capture_output=True, text=True)
        assert run.returncode == 2 and 'requires macOS arm64' in run.stderr, run.stderr
        guard.update(exit=run.returncode, message='requires macOS arm64', work_created=False)

    # Build a synthetic complete receipt (rejected nested-loops/condition-empty, success others).
    OLD = probe.OLD_SENTINEL
    old_sha = sha(OLD)
    receipt = tmp / 'receipt'
    probe_dir = receipt / 'probe'
    probe_dir.mkdir(parents=True)
    (receipt / 'setup').mkdir()
    template = json.loads((repo / 'core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json').read_text())
    roles = ['formula-closure', 'opt', 'clang', 'sdk-tool', 'llvm-as', 'llc', 'sdk-config', 'linker', 'plugin', 'dependency']
    files = [dict(role=role, path='/fixture/' + role, sha256=sha(('file-' + role).encode())) for role in roles]
    manifest = dict(template, build_state='ready', files=files, http_link_inputs=[], link_directories=[])
    manifest_path = tmp / 'compiled-macos-manifest.json'
    manifest_path.write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')
    shutil.copyfile(manifest_path, receipt / 'setup' / 'compiled-macos-manifest.json')
    core_sha, runtime_sha = sha(b'core'), sha(b'runtime')
    for sample in probe.SAMPLES:
        (probe_dir / 'sources').mkdir(exist_ok=True)
        shutil.copyfile(root / 'sources' / (sample['name'] + '.xiao'), probe_dir / 'sources' / (sample['name'] + '.xiao'))

    def make_rss(case_dir):
        process = dict(pgid=100, pid=100, ppid=1, rss_bytes=2048, state='S+',
                       start_time='Tue Dec 15 10:00:00 2026', command='bun')
        sample = dict(seconds=0.1, processes=[process], tree_rss=2048)
        with gzip.open(case_dir / 'rss-samples.jsonl.gz', 'wt', encoding='utf-8') as handle:
            handle.write(json.dumps(sample) + '\n')
        peak = dict(process, peak_rss=2048)
        return dict(sample_count=1, sampled_tree_peak_rss=2048, actual_max_interval_seconds=None,
                    sampling_errors=[], process_peaks=[peak], bun_processes=[peak],
                    rss_sampled_within_1GiB=True)

    def write_cli(case_dir, response):
        (case_dir / 'cli.stdout.log').write_text(json.dumps(response), encoding='utf-8')
        (case_dir / 'cli.stderr.log').write_bytes(b'')

    def plain_record(sample):
        label = sample['name'] + '-plain'
        case_dir = probe_dir / label
        case_dir.mkdir()
        response = dict(type='result', operation='build', exit_code=0, error={}, value=None)
        write_cli(case_dir, response)
        (case_dir / 'run.stdout.log').write_bytes(sample['stdout'])
        (case_dir / 'run.stderr.log').write_bytes(b'')
        plain_ir = b'plain ir ' + sample['name'].encode()
        (case_dir / 'plain.ll').write_bytes(plain_ir)
        rss = make_rss(case_dir)
        exe = sha(('exe-' + label).encode())
        return dict(case=label, source=sample['name'], source_sha256=sample['sha256'], passes=False,
                    repeat=False, argv=['bun', 'main.ts', 'build', 'src', '-o', 'out', '-O0', '--json',
                                        '--emit-llvm', 'plain.ll'], status='success', exit=0, code=None,
                    stage=None, response=response, runtime_exit=0, runtime_harness_timeout=False,
                    runtime_orphans=[], stdout_hex=sample['stdout'].hex(), stderr_hex='',
                    old_exe_sha256=old_sha, old_preserved=False, artifact_sha256_after=exe,
                    exe_sha256=exe, exe_bytes=1000, no_new_ir=True, no_success_cache=True,
                    cache_entries_before=[], cache_entries_after=[], cache_hit=None,
                    plain_ir=dict(bytes=len(plain_ir), sha256=sha(plain_ir)), semantic_equal=True,
                    snapshots={}, wall_seconds=5.0, harness_timeout=False, orphans=[], finished=True,
                    **rss)

    def triple_argv():
        return ['bun', 'main.ts', 'build', 'src', '-o', 'out', '-O0', '--json', '-fla', '-bcf', '-sub', '--obf-seed', '1']

    def reject_record(sample, code, stage):
        label = sample['name'] + '-triple'
        case_dir = probe_dir / label
        case_dir.mkdir()
        response = dict(type='result', operation='build', exit_code=2, error=dict(code=code, phase=stage), value=None)
        write_cli(case_dir, response)
        rss = make_rss(case_dir)
        return dict(case=label, source=sample['name'], source_sha256=sample['sha256'], passes=True,
                    repeat=False, argv=triple_argv(), status='rejected', exit=2, code=code, stage=stage,
                    response=response, old_exe_sha256=old_sha, old_preserved=True, no_new_ir=True,
                    no_success_cache=True, cache_entries_before=[], cache_entries_after=[], snapshots={},
                    wall_seconds=30.0, harness_timeout=False, orphans=[], finished=True, **rss)

    input_ir = b'; ModuleID = "in"\nsource_filename = "in"\ninput\n'
    obf_ir = b'; ModuleID = "obf"\nsource_filename = "obf"\nobf\n'
    embedded = b'define i32 @main() {\n  ret i32 0\n}\n'
    final_ir = probe.canonical(obf_ir) + probe.main_block(embedded)
    counts = {'sub': 1, 'bcf': 2, 'fla': 1}
    report = dict(check='23b-counted-coverage-v1', passes=[
        {'pass': 'sub', 'changed_functions': ['xiao_entry'],
         'functions': [dict(function='xiao_entry', transformations=1)]},
        {'pass': 'bcf', 'changed_functions': ['xiao_entry'],
         'functions': [dict(function='xiao_entry', transformations=2)]},
        {'pass': 'fla', 'changed_functions': ['xiao_entry'],
         'functions': [dict(function='xiao_entry', transformations=1)]}])

    def success_record(sample, repeat=False, base=None):
        base = probe_dir if base is None else base
        label = sample['name'] + '-triple' + ('-repeat' if repeat else '')
        case_dir = base / label
        case_dir.mkdir()
        response = dict(type='result', operation='build', exit_code=0, error={},
                        value=dict(kind='obfuscation', value=json.dumps(dict(cache_hit=repeat))))
        write_cli(case_dir, response)
        (case_dir / 'run.stdout.log').write_bytes(sample['stdout'])
        (case_dir / 'run.stderr.log').write_bytes(b'')
        identity = dict(
            domain='xiao.obfuscation.v1', target='triple=aarch64-apple-darwin;pointer_width=64;endian=Little;format=MachO',
            budget_policy=probe.POLICY, tools=dict(budget=probe.POLICY, files=manifest['files']),
            core_sha256=core_sha, config=dict(passes=['sub', 'bcf', 'fla'], schema_version=1, seed='1'),
            optimization=0, runtime_link_inputs=dict(archives=[dict(sha256=runtime_sha)]),
            report=report, final_ir_sha256=sha(final_ir), source_ir_sha256=sha(input_ir))
        identity_path = case_dir / 'identity.json'
        identity_path.write_text(json.dumps(identity, indent=2) + '\n', encoding='utf-8')
        snapshots = {}
        extra = {}
        if not repeat:
            for name, data in [('input.ll', input_ir), ('obfuscated.ll', obf_ir), ('embedded.ll', embedded)]:
                target = case_dir / (name + '.gz')
                with gzip.open(target, 'wb') as handle:
                    handle.write(data)
                snapshots[name] = dict(bytes=len(data), sha256=sha(data),
                                       scope='last observed; only identity-matched success proves complete IR')
            extra['ir'] = dict(input_bytes=len(input_ir), final_bytes=len(final_ir),
                               growth=len(final_ir) / len(input_ir), final_sha256=sha(final_ir),
                               matches_identity=True)
        rss = make_rss(case_dir)
        exe = sha(('exe-' + sample['name'] + '-triple').encode())
        row = dict(case=label, source=sample['name'], source_sha256=sample['sha256'], passes=True,
                   repeat=repeat, argv=triple_argv(), status='success', exit=0, code=None, stage=None,
                   response=response, runtime_exit=0, runtime_harness_timeout=False, runtime_orphans=[],
                   stdout_hex=sample['stdout'].hex(), stderr_hex='', old_exe_sha256=old_sha,
                   old_preserved=False, artifact_sha256_after=exe, exe_sha256=exe, exe_bytes=1000,
                   no_new_ir=True, cache_hit=repeat,
                   cache_entries_before=['entry'] if repeat else [], cache_entries_after=['entry'],
                   no_success_cache=False, semantic_equal=True, identity_sha256=sha(identity_path.read_bytes()),
                   identity_config=identity['config'], budget_policy=probe.POLICY, core_sha256=core_sha,
                   target=identity['target'], counts=counts,
                   changed_functions={entry['pass']: len(entry['changed_functions']) for entry in report['passes']},
                   snapshots=snapshots, wall_seconds=45.0, harness_timeout=False, orphans=[], finished=True, **rss)
        if repeat:
            row['repeat_equal'] = True
        row.update(extra)
        return row

    records = []
    for sample in probe.SAMPLES:
        records.append(plain_record(sample))
        if sample['name'] == 'nested-loops':
            records.append(reject_record(sample, 'X11-CLI-OBF-008', 'zero-changed'))
        elif sample['name'] == 'condition-empty':
            records.append(reject_record(sample, 'X11-CLI-OBF-007', 'ir-growth-or-size'))
        else:
            records.append(success_record(sample, False))
            records.append(success_record(sample, True))
    outcomes = dict(collections.Counter(row['status'] for row in records))
    summary = dict(
        schema_version=1, scope='synthetic contract fixture; not macOS evidence', policy=probe.POLICY,
        complete=True, records=records,
        samples=[dict(name=sample['name'], shape=sample['shape'], bytes=sample['bytes'], sha256=sample['sha256'],
                      expected_plain_exit=0, expected_plain_stdout_hex=sample['stdout'].hex(),
                      expected_plain_stderr_hex='') for sample in probe.SAMPLES],
        host=dict(platform='darwin', machine='arm64', uname=['Darwin', 'fixture', '24.6.0', 'arm64'],
                  python='3.12', mac_ver=['15.0', '', 'arm64']),
        materials=dict(core=dict(path='/fixture/core', bytes=10, sha256=core_sha),
                       runtime=dict(path='/fixture/runtime', bytes=10, sha256=runtime_sha),
                       manifest=dict(path=str(manifest_path), bytes=manifest_path.stat().st_size,
                                     sha256=sha(manifest_path.read_bytes())),
                       manifest_files=manifest['files']),
        allowed_rejections=probe.ALLOWED_REJECTIONS, outcomes=outcomes,
        successes=outcomes.get('success', 0), rejections=outcomes.get('rejected', 0),
        method='synthetic fixture', uncovered=[], release_authorized=False)
    summary_path = receipt / 'macos-deep-cfg.json'
    summary_path.write_text(json.dumps(summary, indent=2) + '\n', encoding='utf-8')
    verification = tmp / 'verification.json'
    cmd = [sys.executable, str(root / 'verify-macos-deep-cfg.py'), '--receipt', str(receipt),
           '--repo', str(repo), '--manifest', str(manifest_path), '--output', str(verification)]
    result = subprocess.run(cmd, capture_output=True, text=True)
    assert result.returncode == 0, result.stderr
    verified = json.loads(verification.read_text(encoding='utf-8'))
    assert verified['complete'] is True and verified['builds'] == len(records) == 13
    assert verified['successes'] == 11 and verified['rejections'] == 2

    tamper_cases = []
    original = summary_path.read_bytes()

    def expect_verify_failure(label, rcpt=None, contains=None):
        target = receipt if rcpt is None else rcpt
        out = tmp / ('tamper-' + label + '.json')
        run = subprocess.run([sys.executable, str(root / 'verify-macos-deep-cfg.py'),
                              '--receipt', str(target), '--repo', str(repo),
                              '--manifest', str(manifest_path), '--output', str(out)],
                             capture_output=True, text=True)
        assert run.returncode != 0, ('tamper accepted', label, run.stdout, run.stderr)
        if contains is not None:
            assert contains in run.stderr, ('wrong failure reason', label, contains, run.stderr)
        tamper_cases.append(label)
        return run

    data = json.loads(original)
    next(row for row in data['records'] if row['case'] == 'wide-16-triple')['stdout_hex'] = b'bad\n'.hex()
    summary_path.write_text(json.dumps(data), encoding='utf-8')
    expect_verify_failure('success-stdout-mismatch')
    data = json.loads(original)
    next(row for row in data['records'] if row['case'] == 'nested-loops-triple')['old_preserved'] = False
    summary_path.write_text(json.dumps(data), encoding='utf-8')
    expect_verify_failure('rejected-old-artifact-not-preserved')
    data = json.loads(original)
    next(row for row in data['records'] if row['case'] == 'deep-8-triple')['ir']['growth'] = 129
    summary_path.write_text(json.dumps(data), encoding='utf-8')
    expect_verify_failure('growth-over-128x')
    summary_path.write_bytes(original)
    identity_file = probe_dir / 'deep-8-triple' / 'identity.json'
    identity_original = identity_file.read_bytes()
    identity = json.loads(identity_original)
    identity['core_sha256'] = sha(b'other-core')
    identity_file.write_text(json.dumps(identity), encoding='utf-8')
    expect_verify_failure('identity-core-mismatch')
    identity_file.write_bytes(identity_original)
    oversize = probe_dir / 'oversize.log'
    oversize.write_bytes(b'x' * (1024 * 1024))
    expect_verify_failure('probe-file-1MiB')
    oversize.unlink()
    key_file = probe_dir / 'leak.pem'
    key_file.write_bytes(b'-----BEGIN PRIVATE KEY-----\nfixture\n')
    expect_verify_failure('private-key-material')
    key_file.unlink()
    assert subprocess.run(cmd, capture_output=True, text=True).returncode == 0

    def copy_receipt(name):
        target = tmp / ('tamper-receipt-' + name)
        shutil.copytree(receipt, target)
        return target

    def summary_data(rcpt):
        return json.loads((rcpt / 'macos-deep-cfg.json').read_text(encoding='utf-8'))

    def write_summary(rcpt, data):
        counts = collections.Counter(row['status'] for row in data['records'])
        data['outcomes'] = dict(counts)
        data['successes'] = counts.get('success', 0)
        data['rejections'] = counts.get('rejected', 0)
        (rcpt / 'macos-deep-cfg.json').write_text(json.dumps(data), encoding='utf-8')

    def rejection_response(code, stage):
        return dict(type='result', operation='build', exit_code=2,
                    error=dict(code=code, phase=stage), value=None)

    def set_case_rejected(rcpt, case, code, stage, drop_repeat=False):
        data = summary_data(rcpt)
        row = next(r for r in data['records'] if r['case'] == case)
        response = rejection_response(code, stage)
        row.update(status='rejected', exit=2, code=code, stage=stage, repeat=False, response=response,
                   old_preserved=True, no_new_ir=True, no_success_cache=True,
                   cache_entries_before=[], cache_entries_after=[], snapshots={}, runtime_exit=None)
        for key in ['identity_sha256', 'ir', 'cache_hit', 'identity_config', 'budget_policy',
                    'core_sha256', 'target', 'counts', 'changed_functions', 'semantic_equal']:
            row.pop(key, None)
        case_dir = rcpt / 'probe' / case
        for path in list(case_dir.iterdir()):
            if path.name not in ('cli.stdout.log', 'cli.stderr.log', 'rss-samples.jsonl.gz'):
                path.unlink()
        (case_dir / 'cli.stdout.log').write_text(json.dumps(response), encoding='utf-8')
        if drop_repeat:
            repeat_case = case + '-repeat'
            shutil.rmtree(rcpt / 'probe' / repeat_case)
            data['records'] = [r for r in data['records'] if r['case'] != repeat_case]
        write_summary(rcpt, data)

    # Fixed success sample regressing to an allowed-looking rejection must fail.
    rcpt = copy_receipt('success-to-rejected')
    set_case_rejected(rcpt, 'wide-16-triple', 'X11-CLI-OBF-007', 'ir-growth-or-size', drop_repeat=True)
    expect_verify_failure('success-sample-changed-to-rejected', rcpt, 'wide-16-triple-repeat')

    # Environment/job failure stages are no longer admissible sample outcomes.
    rcpt = copy_receipt('environment-failure')
    data = summary_data(rcpt)
    response = rejection_response('X11-CLI-OBF-007', 'time-or-memory-budget')
    row = next(r for r in data['records'] if r['case'] == 'nested-loops-triple')
    row.update(code='X11-CLI-OBF-007', stage='time-or-memory-budget', response=response)
    (rcpt / 'probe' / 'nested-loops-triple' / 'cli.stdout.log').write_text(json.dumps(response), encoding='utf-8')
    write_summary(rcpt, data)
    expect_verify_failure('environment-failure-stage', rcpt, 'sample rejection mismatch')

    # Wrong stage on a fixed rejected sample fails even if it was in the old wide set.
    rcpt = copy_receipt('wrong-stage')
    data = summary_data(rcpt)
    response = rejection_response('X11-CLI-OBF-008', 'unsupported-skip')
    row = next(r for r in data['records'] if r['case'] == 'nested-loops-triple')
    row.update(code='X11-CLI-OBF-008', stage='unsupported-skip', response=response)
    (rcpt / 'probe' / 'nested-loops-triple' / 'cli.stdout.log').write_text(json.dumps(response), encoding='utf-8')
    write_summary(rcpt, data)
    expect_verify_failure('wrong-stage-rejected', rcpt, 'sample rejection mismatch')

    # Missing repeat for a fixed success sample must fail.
    rcpt = copy_receipt('missing-repeat')
    data = summary_data(rcpt)
    shutil.rmtree(rcpt / 'probe' / 'deep-8-triple-repeat')
    data['records'] = [r for r in data['records'] if r['case'] != 'deep-8-triple-repeat']
    write_summary(rcpt, data)
    expect_verify_failure('missing-repeat', rcpt, 'deep-8-triple-repeat')

    # Fixed rejection sample becoming a complete-looking success+repeat must fail
    # (the pre-C10 verify accepted this complete-looking 12 success/1 rejected receipt).
    rcpt = copy_receipt('rejected-to-success')
    data = summary_data(rcpt)
    shutil.rmtree(rcpt / 'probe' / 'condition-empty-triple')
    empty_sample = next(sample for sample in probe.SAMPLES if sample['name'] == 'condition-empty')
    new_row = success_record(empty_sample, False, base=rcpt / 'probe')
    new_repeat = success_record(empty_sample, True, base=rcpt / 'probe')
    data['records'] = [new_row if row['case'] == 'condition-empty-triple' else row
                       for row in data['records']]
    data['records'].append(new_repeat)
    write_summary(rcpt, data)
    expect_verify_failure('rejected-sample-changed-to-success', rcpt, 'condition-empty-triple-repeat')

    # Finalize boundedness/secret tests on copies.
    fin_receipt = tmp / 'fin-receipt'
    shutil.copytree(receipt, fin_receipt)
    prep = tmp / 'prepare-receipt'
    prep.mkdir()
    (prep / 'prepare.log').write_text('fixture prepare ok\n', encoding='utf-8')
    (prep / 'oversize.log').write_bytes(b'y' * (1024 * 1024))
    shutil.copyfile(manifest_path, prep / 'compiled-macos-manifest.json')
    fin = subprocess.run([sys.executable, str(root / 'finalize-macos-deep-cfg.py'),
                          '--receipt', str(fin_receipt), '--repo', str(repo),
                          '--prepare-receipt', str(prep), '--prepare-outcome', 'success',
                          '--build-outcome', 'success', '--probe-outcome', 'success', '--verify-outcome', 'success'],
                         capture_output=True, text=True)
    assert fin.returncode == 0, fin.stderr
    assert (fin_receipt / 'ci.json').is_file() and (fin_receipt / 'index.json').is_file()
    omitted = json.loads((fin_receipt / 'omitted.json').read_text())
    assert any(item['path'] == 'setup/oversize.log' and item['reason'] == 'source-exceeds-1MiB'
               for item in omitted['omitted']), omitted
    fin_verify = subprocess.run([sys.executable, str(root / 'verify-macos-deep-cfg.py'),
                                 '--receipt', str(fin_receipt), '--repo', str(repo)],
                                capture_output=True, text=True)
    assert fin_verify.returncode == 0, fin_verify.stderr

    leak_receipt = tmp / 'leak-receipt'
    shutil.copytree(receipt, leak_receipt)
    (leak_receipt / 'probe' / 'leaked-key.txt').write_bytes(b'-----BEGIN PRIVATE KEY-----\nfixture\n')
    fin_leak = subprocess.run([sys.executable, str(root / 'finalize-macos-deep-cfg.py'),
                               '--receipt', str(leak_receipt), '--repo', str(repo)],
                              capture_output=True, text=True)
    assert fin_leak.returncode == 1, (fin_leak.returncode, fin_leak.stderr)
    assert not (leak_receipt / 'probe' / 'leaked-key.txt').exists()
    assert (tmp / 'leak-receipt-quarantine' / 'probe' / 'leaked-key.txt').is_file()

    out = dict(
        scope='synthetic local contracts and receipt fixtures only, no macOS execution',
        workflow_contract=True, workflow=dict(runs_on='macos-15', timeout_minutes=120,
                                              dispatch_only=True, workflow_dispatch=True, push_trigger=False,
                                              steps=len(steps), referenced_paths=referenced),
        workflow_negative_cases=workflow_negative_cases,
        probe_self_check=True, non_darwin_guard=guard,
        sample_constants=True, expected_outcomes=probe.EXPECTED_OUTCOMES,
        allowed_rejections=accepted, invalid_rejections_blocked=blocked,
        synthetic_receipt=dict(builds=verified['builds'], successes=verified['successes'],
                               rejections=verified['rejections'], tamper_cases=tamper_cases,
                               verify_after_restore=True),
        finalize=dict(oversize_setup_omitted=True, verify_after_finalize=True,
                      private_key_quarantined_and_exit_1=True),
        passed=True, macos_executed=False)
    checks.joinpath('contracts.json').write_text(json.dumps(out, indent=2) + '\n', encoding='utf-8')
print(str(accepted) + ' allowed rejection cells; ' + str(len(blocked)) + ' invalid rejection classes blocked; '
      + str(len(workflow_negative_cases)) + ' workflow negative cases rejected; 13-build synthetic receipt verified; '
      + str(len(tamper_cases)) + ' tamper classes rejected; finalize bounds/secret checks passed')
