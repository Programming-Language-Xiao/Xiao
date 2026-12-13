"""Static conservation checks; run from the repository root."""
import json
from pathlib import Path
import subprocess
import yaml

ROOT = Path(__file__).parent
WORKFLOW = '.github/workflows/maintenance-regression.yml'
old = yaml.safe_load(subprocess.check_output(['git', 'show', 'HEAD:' + WORKFLOW], text=True, encoding='utf-8'))
new = yaml.safe_load(Path(WORKFLOW).read_text(encoding='utf-8'))
previous = old['jobs']['native-regression']['steps']
current = new['jobs']['native-regression']['steps']
by_name = {step['name']: step for step in current}
checks = []
for step in previous:
    name = step['name']
    if name.startswith('Build runtime and run'):
        # Setup moved to shared steps; every original build/test command is unchanged.
        original = step['run'][step['run'].index('python'):]
        assert original in by_name[name]['run'], name
    elif name == 'Run B8 native tutorials, pressure and performance':
        assert 'b8-native.py' in by_name['Run B8 native tutorials, ABI probes and pressure']['run']
        assert 'b8-pressure.py' in by_name['Run B8 native tutorials, ABI probes and pressure']['run']
        assert 'b8-performance.py' in by_name['Run B8 native performance']['run']
    else:
        assert name in by_name, name
        if 'run' in step:
            assert any(candidate.get('run') == step['run'] for candidate in current if candidate['name'] == name), name
    checks.append(name)
for path in Path('.github/workflows').glob('*.yml'):
    yaml.safe_load(path.read_text(encoding='utf-8'))
assert not any(step.get('continue-on-error') for step in current)
assert new['jobs']['native-regression']['strategy']['fail-fast'] is False
events = new.get('on', new.get(True))  # PyYAML uses YAML 1.1 booleans.
assert set(('push', 'pull_request', 'schedule', 'release', 'workflow_dispatch')) <= events.keys()
for step in current:
    name = step['name']
    if name.startswith(('Run B3', 'Run B4', 'Run B5', 'Run B6', 'Run B7', 'Measure B', 'Run and audit B')):
        assert "env.XIAO_CI_FULL == '1'" in step['if'], name
assert 'XIAO_CI_FULL' not in by_name['Run B8 native tutorials, ABI probes and pressure']['if']
for job in new['jobs'].values():
    for step in job['steps']:
        if step.get('uses') == 'Swatinem/rust-cache@v2':
            assert step['with']['workspaces'] == 'core/rust -> target'
workspace_gates = yaml.safe_load(Path('.github/workflows/workspace-gates.yml').read_text(encoding='utf-8'))
for step in workspace_gates['jobs']['linux-workspace-gates']['steps']:
    if step.get('uses') == 'Swatinem/rust-cache@v2':
        for entry in step['with']['workspaces'].splitlines():
            root, target = map(str.strip, entry.split('->'))
            assert Path(root, 'Cargo.toml').is_file(), root
            assert target == 'target'
fast = by_name['Run B8 native tutorials, ABI probes and pressure']
performance = by_name['Run B8 native performance']
fetch = by_name['Fetch B8 core workspace dependencies']
assert fetch['id'] == 'b8-fetch'
assert fetch['run'] == 'cargo fetch --locked --manifest-path core/rust/Cargo.toml'
assert fetch['if'] == '${{ !cancelled() }}'
assert current.index(fetch) < current.index(fast)
assert current.index(by_name['Cache Rust dependencies']) < current.index(fetch)
assert current.index(by_name['Configure locked Cargo and numeric environment']) < current.index(fetch)
assert "steps.b8-fetch.outcome == 'success'" in fast['if']
assert '"--locked", "--offline"' in Path('tools/gates/b8-native.py').read_text(encoding='utf-8')

assert fast['id'] == 'b8-native'
for tool in ('XIAO_LLVM_AR', 'XIAO_LLVM_NM'):
    assert fast['run'].index('$env:' + tool + ' =') < fast['run'].index('b8-runtime-archives.py')
    assert '$env:' + tool + ' =' in performance['run']
for os_name in ('Windows', 'Linux', 'macOS'):
    setup = by_name[f'Setup {os_name} native tools']
    assert 'XIAO_CI_FULL' not in setup['if']
    assert current.index(setup) < current.index(fast)
    for tool in ('XIAO_CLANG', 'XIAO_LLVM_AS', 'XIAO_LLC'):
        assert tool in setup['run'] and 'GITHUB_ENV' in setup['run']
assert current.index(fast) < current.index(performance)
assert performance['env']['B8_NATIVE_OUTCOME'] == '${{ steps.b8-native.outcome }}'
assert "$env:B8_NATIVE_OUTCOME -ne 'success'" in performance['run']
assert "!cancelled() && env.XIAO_CI_FULL == '1'" in performance['if']
result = {'yaml': 'pass (all workflows)', 'historical_native_steps_preserved': checks,
          'review_followup': {'cache_paths': 'pass: four maintenance caches use one parent target',
                              'workspace_gates_manifests': 'pass: three independent roots exist',
                              'b8_fast_environment': 'pass: OS setup, locked workspace fetch, AR/NM and archives',
                              'b8_offline_dependencies': 'pass: shared fetch precedes B8 and gates its execution; offline retained',
                              'b8_performance_dependency': 'pass: ordered after native with explicit successful-outcome guard',
                              'action_source_sha': 'd1527c8f67ef9af357290475d4af4b0fab8f12e0'},
          'native_step_count_before': len(previous), 'native_step_count_after': len(current),
          'failure_masking': False, 'actionlint': {'version': '1.7.12', 'exit_code': 0},
          'runtime_validation': 'first fast run 48970293751 attempt 1 head 398170a0: Linux B8 failed on offline base64 v0.23.1 download; fix pending central push; no commit/push',
          'remote_failure': {'run_id': 48970293751, 'attempt': 1, 'head': '398170a0c72abea3c9c996a07bb60c7073a68c5f', 'job_id': 150619326201, 'artifact': 'b8-native-Linux-48970293751-1', 'artifact_inventory': 'logs/fast-first-artifacts.json', 'stderr': 'logs/fast-first-linux-carrier.stderr.log', 'cause': 'workspace dependency cache incomplete before offline exact driver test'},
          'target_25_minutes_verified': False}
assert old['jobs']['workspace-default-tests']['steps'] == new['jobs']['workspace-default-tests']['steps']
assert new['jobs']['workspace-default-tests']['timeout-minutes'] == "${{ github.event_name == 'workflow_dispatch' && inputs.b1_f10 && 60 || 40 }}"
assert new['jobs']['native-regression']['timeout-minutes'] == 150
for job in ('deterministic-size', 'security-maintenance'):
    assert new['jobs'][job]['timeout-minutes'] == 20
assert workspace_gates['jobs']['linux-workspace-gates']['timeout-minutes'] == 40
result['timeout_followup'] = {
    'run': 48974239895, 'default_tests_conclusion': 'cancelled after 20m16s',
    'default_tests_timeout_minutes': 40, 'b1_f10_timeout_minutes': 60,
    'default_tests_steps_unchanged': True,
    'other_timeouts': 'native 150; size/security 20 (unchanged); workspace gates 40',
    'post_fix_remote_validation': 'pending; no commit/push performed',
}
baseline_workspace = yaml.safe_load(subprocess.check_output(['git', 'show', 'HEAD:.github/workflows/workspace-gates.yml'], text=True, encoding='utf-8'))
assert baseline_workspace['jobs']['linux-workspace-gates']['steps'] == workspace_gates['jobs']['linux-workspace-gates']['steps']
result['workspace_timeout_followup'] = {
    'run': 49060070716, 'commit': '15f9979d',
    'observed': 'cancelled after 20m08s at 20-minute limit',
    'timeout_minutes': 40, 'steps_unchanged': True,
    'size_security_timeout_minutes': 20,
    'size_security_basis': 'baseline 2.4–4.8 minutes; prior full run 1m57s/1m48s',
    'post_fix_remote_validation': 'pending; no commit/push performed',
}
(ROOT / 'verification.json').write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
print(json.dumps(result, ensure_ascii=False, indent=2))
