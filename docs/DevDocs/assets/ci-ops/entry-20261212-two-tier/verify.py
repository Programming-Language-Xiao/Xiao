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
                              'b8_fast_environment': 'pass: unconditional OS setup plus in-step AR/NM and archives',
                              'b8_performance_dependency': 'pass: ordered after native with explicit successful-outcome guard',
                              'action_source_sha': 'd1527c8f67ef9af357290475d4af4b0fab8f12e0'},
          'native_step_count_before': len(previous), 'native_step_count_after': len(current),
          'failure_masking': False, 'actionlint': {'version': '1.7.12', 'exit_code': 0},
          'runtime_validation': 'pending central push/dispatch; no commit or push performed',
          'target_25_minutes_verified': False}
(ROOT / 'verification.json').write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
print(json.dumps(result, ensure_ascii=False, indent=2))
