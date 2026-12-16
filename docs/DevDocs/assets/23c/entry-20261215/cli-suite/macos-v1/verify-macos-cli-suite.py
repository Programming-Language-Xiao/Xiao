"""Independently verify imported 23C-MACOS-CLI-SUITE receipts.

Checks receipt integrity, runner platform (macOS arm64), bounded/secret-free files,
index hashes, recorded logs/exit codes and parsed Bun counts. A local verify never
substitutes for macOS execution evidence; use --require-pass to also demand all
suites green.
"""
import argparse
import hashlib
import json
import pathlib
import re
import sys

P = pathlib.Path
MAX_BYTES = 1024 * 1024
MARKER_PREFIX = b'[... TRUNCATED 23C-MACOS-CLI-SUITE LOG:'
SECRET_PATTERNS = [
    re.compile(rb'BEGIN [A-Z0-9 ]*PRIVATE KEY-----'),
    re.compile(rb'\bghp_[A-Za-z0-9]{30,}\b'),
    re.compile(rb'\bgithub_pat_[A-Za-z0-9_]{20,}\b'),
    re.compile(rb'\bgh[osur]_[A-Za-z0-9]{30,}\b'),
]
SUITES = [
    dict(key='install', log='logs/install.log', exit='setup/install.exit', kind='setup'),
    dict(key='cli_tests', log='logs/cli-tests.log', exit='setup/cli-tests.exit', kind='tests'),
    dict(key='typecheck', log='logs/typecheck.log', exit='setup/typecheck.exit', kind='check'),
    dict(key='focused', log='logs/focused.log', exit='setup/focused.exit', kind='tests'),
    dict(key='docs', log='logs/docs.log', exit='setup/docs.exit', kind='check'),
    dict(key='usedocs', log='logs/usedocs.log', exit='setup/usedocs.exit', kind='check'),
    dict(key='layout', log='logs/layout.log', exit='setup/layout.exit', kind='check'),
]
HEX64 = re.compile(r'^[0-9a-f]{64}$')
HEX40 = re.compile(r'^[0-9a-f]{40}$')
TEMPLATE_FILES = {'README.md', 'finalize-macos-cli-suite.py', 'verify-macos-cli-suite.py'}


def check(condition, message):
    if not condition:
        raise AssertionError(message)


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha_file(path):
    return sha_bytes(path.read_bytes())


def secret_hit(data):
    return any(pattern.search(data) for pattern in SECRET_PATTERNS)


def parse_bun_counts(text):
    text = re.sub(r'\x1b\[[0-9;]*m', '', text)

    def last_int(pattern):
        matches = re.findall(pattern, text, re.MULTILINE)
        return int(matches[-1]) if matches else None

    passed = last_int(r'^\s*(\d+)\s+pass\s*$')
    failed = last_int(r'^\s*(\d+)\s+fail\s*$')
    skipped = last_int(r'^\s*(\d+)\s+skip\s*$')
    expect_calls = last_int(r'^\s*(\d+)\s+expect\(\) calls\s*$')
    ran = re.findall(r'^Ran (\d+) tests? across (\d+) files?\. \[([0-9.]+)s\]', text, re.MULTILINE)
    totals = dict(tests=int(ran[-1][0]), files=int(ran[-1][1]), seconds=float(ran[-1][2])) if ran else {}
    if passed is not None and failed is not None and skipped is None:
        skipped = 0
    return dict(pass_count=passed, skip_count=skipped, fail_count=failed,
                expect_calls=expect_calls, **totals)


def load_json(path):
    check(path.is_file(), f'missing JSON file: {path}')
    return json.loads(path.read_text(encoding='utf-8'))


def verify(receipt, require_pass):
    check(receipt.is_dir(), f'receipt directory missing: {receipt}')
    summary = load_json(receipt / 'summary.json')
    ci = load_json(receipt / 'ci.json')
    index = load_json(receipt / 'index.json')
    check(summary.get('schema_version') == 1, 'summary schema_version != 1')
    check(ci.get('schema_version') == 1, 'ci schema_version != 1')
    check(index.get('schema_version') == 1, 'index schema_version != 1')
    check(summary.get('batch') == '23C-MACOS-CLI-SUITE', 'unexpected batch')
    check(summary.get('release_authorized') is False and ci.get('release_authorized') is False,
          'release_authorized must remain false')
    check(summary.get('problems') == [] and ci.get('problems') == [],
          f'receipt recorded problems: {ci.get("problems")}')

    runner = ci.get('runner', {})
    check(runner.get('os') == 'macOS', f'runner os is not macOS: {runner.get("os")}')
    check(str(runner.get('arch', '')).upper() == 'ARM64', f'runner arch is not ARM64: {runner.get("arch")}')
    host = summary.get('host', {})
    check(host.get('system', '').lower() == 'darwin', f'host system is not Darwin: {host.get("system")}')
    check(str(host.get('machine', '')).lower() in ('arm64', 'aarch64'),
          f'host machine is not arm64: {host.get("machine")}')
    check(ci.get('host') == host, 'summary and ci host metadata differ')
    workflow = summary.get('workflow') or ''
    check('macOS CLI suite' in workflow and ci.get('workflow') == workflow,
          f'unexpected workflow: {workflow!r}')
    run_id, attempt = str(summary.get('run_id') or ''), str(summary.get('run_attempt') or '')
    check(run_id.isdigit() and attempt.isdigit(), f'invalid run identity: {run_id}/{attempt}')
    check(ci.get('run_id') == run_id and ci.get('run_attempt') == attempt,
          'summary and ci run identity differ')
    expected_artifact = f'macos-cli-suite-{run_id}-{attempt}'
    check(ci.get('artifact', {}).get('name') == expected_artifact,
          f'artifact name mismatch: {ci.get("artifact", {}).get("name")}')
    check(ci.get('artifact', {}).get('max_single_file_bytes') == MAX_BYTES,
          'unexpected artifact max size')
    check(ci.get('event') in ('push', 'workflow_dispatch'), f'unexpected event: {ci.get("event")}')
    check(HEX40.match(str(ci.get('sha') or '')), f'invalid sha: {ci.get("sha")}')
    check(str(ci.get('ref') or '').startswith('refs/heads/'), f'invalid ref: {ci.get("ref")}')
    check(summary.get('sha') == ci.get('sha') and summary.get('ref') == ci.get('ref')
          and summary.get('event') == ci.get('event'), 'summary and ci identity differ')
    for name, identity in (ci.get('materials') or {}).items():
        if identity is None:
            continue
        check(isinstance(identity.get('path'), str) and identity.get('bytes', 0) > 0
              and HEX64.match(str(identity.get('sha256') or '')), f'invalid material record: {name}')

    summary_id = ci.get('summary', {})
    check(summary_id.get('path') == 'summary.json', 'ci summary path mismatch')
    check(summary_id.get('bytes') == (receipt / 'summary.json').stat().st_size, 'ci summary bytes mismatch')
    check(summary_id.get('sha256') == sha_file(receipt / 'summary.json'), 'ci summary sha256 mismatch')

    actual_files = sorted(p for p in receipt.rglob('*') if p.is_file())
    for path in actual_files:
        rel = path.relative_to(receipt).as_posix()
        check('..' not in P(rel).parts and not rel.startswith('/'), f'unsafe relative path: {rel}')
        size = path.stat().st_size
        check(size < MAX_BYTES, f'file >= 1MiB: {rel} ({size} bytes)')
        check(not any(token in path.name for token in ['server-key', 'untrusted-key']) and path.suffix != '.pk8',
              f'forbidden key file name: {rel}')
        check(not secret_hit(path.read_bytes()), f'secret pattern found in: {rel}')
    listed = {item['path']: item for item in index.get('files', [])}
    actual_names = {p.relative_to(receipt).as_posix() for p in actual_files if p.relative_to(receipt).as_posix() != 'index.json'}
    check(set(listed) == actual_names - TEMPLATE_FILES,
          f'index file set mismatch: missing={sorted((actual_names - TEMPLATE_FILES) - set(listed))} '
          f'extra={sorted(set(listed) - (actual_names - TEMPLATE_FILES))}')
    for rel, item in listed.items():
        path = receipt / rel
        check(item.get('bytes') == path.stat().st_size, f'index bytes mismatch: {rel}')
        check(item.get('sha256') == sha_file(path), f'index sha256 mismatch: {rel}')

    omitted = ci.get('omitted', [])
    check(isinstance(omitted, list), 'ci omitted is not a list')
    summary_omitted = summary.get('omitted', [])
    check(len(summary_omitted) == len(omitted), 'summary/ci omitted count differ')
    check([(item.get('path'), item.get('reason')) for item in summary_omitted]
          == [(item.get('path'), item.get('reason')) for item in omitted], 'summary/ci omitted entries differ')
    omitted_path = receipt / 'omitted.json'
    if omitted:
        check(omitted_path.is_file(), 'omitted.json missing while ci.omitted is non-empty')
        check(load_json(omitted_path).get('omitted') == omitted, 'omitted.json differs from ci.omitted')
    else:
        check(not omitted_path.exists(), 'unexpected omitted.json')
    truncated_paths = set()
    for item in omitted:
        rel, reason = item.get('path'), item.get('reason')
        check(isinstance(rel, str) and rel, 'omitted entry missing path')
        if reason == 'truncated-head-tail':
            path = receipt / rel
            check(path.is_file(), f'truncated log missing: {rel}')
            data = path.read_bytes()
            check(MARKER_PREFIX in data, f'truncation marker missing: {rel}')
            check(item.get('final_bytes') == len(data), f'truncated final_bytes mismatch: {rel}')
            check(item.get('final_sha256') == sha_bytes(data), f'truncated final_sha256 mismatch: {rel}')
            check(HEX64.match(str(item.get('original_sha256') or '')), f'truncated original_sha invalid: {rel}')
            check(item.get('original_bytes', 0) > len(data), f'truncated original_bytes invalid: {rel}')
            check(item.get('omitted_middle_bytes') == item.get('original_bytes') - item.get('kept_head_bytes', 0)
                  - item.get('kept_tail_bytes', 0), f'truncated accounting invalid: {rel}')
            truncated_paths.add(rel)
        elif reason == 'secret-or-key-material':
            check(not (receipt / rel).exists(), f'quarantined file still present: {rel}')
            check(HEX64.match(str(item.get('sha256') or '')), f'quarantined sha invalid: {rel}')
        elif reason == 'exceeds-1MiB':
            check(not (receipt / rel).exists(), f'oversize file still present: {rel}')
        else:
            raise AssertionError(f'unknown omitted reason: {reason}')

    results = summary.get('results', {})
    ci_results = ci.get('results', {})
    check(set(results) == {suite['key'] for suite in SUITES}, f'unexpected suite keys: {sorted(results)}')
    check(ci_results == results, 'summary and ci results differ')
    check(ci.get('outcomes') == summary.get('outcomes'), 'summary and ci outcomes differ')
    check(ci.get('exit_codes') == {key: results[key].get('exit') for key in results},
          'ci exit codes differ from results')
    for suite in SUITES:
        key = suite['key']
        entry = results[key]
        check(summary['outcomes'].get(key) == entry.get('outcome'), f'outcome mismatch for {key}')
        outcome = entry.get('outcome')
        check(outcome in ('success', 'failure', 'cancelled', 'skipped', 'not_run'), f'unknown outcome for {key}: {outcome}')
        exit_path = receipt / suite['exit']
        recorded_exit = entry.get('exit')
        if exit_path.is_file():
            text = exit_path.read_text(encoding='utf-8', errors='replace').strip()
            check(re.fullmatch(r'-?\d+', text) is not None, f'invalid exit file for {key}')
            check(int(text) == recorded_exit, f'exit code mismatch for {key}')
        else:
            check(recorded_exit is None, f'exit recorded without exit file for {key}')
        log_path = receipt / suite['log']
        if outcome in ('success', 'failure'):
            check(log_path.is_file(), f'log missing for {key}')
            data = log_path.read_bytes()
            check(entry.get('log') == suite['log'], f'log path mismatch for {key}')
            check(entry.get('log_bytes') == len(data), f'log bytes mismatch for {key}')
            check(entry.get('log_sha256') == sha_bytes(data), f'log sha256 mismatch for {key}')
            check(entry.get('log_truncated') is (suite['log'] in truncated_paths),
                  f'log_truncated flag mismatch for {key}')
            if suite['kind'] == 'tests':
                parsed = parse_bun_counts(data.decode('utf-8', errors='replace'))
                for field, value in parsed.items():
                    check(entry.get(field) == value, f'{key} {field} mismatch: {entry.get(field)} != {value}')
                check('pass_count' in entry and 'fail_count' in entry, f'{key} missing parsed counts')
        else:
            check(recorded_exit is None and entry.get('log') is None and not log_path.exists(),
                  f'unexpected exit/log for skipped {key}')
            check(entry.get('log_truncated') is False, f'unexpected truncation flag for skipped {key}')
        expected_pass = outcome == 'success' and recorded_exit == 0 and entry.get('log') is not None
        if suite['kind'] == 'tests':
            expected_pass = expected_pass and entry.get('fail_count') == 0 and entry.get('pass_count') is not None
        check(entry.get('passed') is expected_pass, f'passed flag mismatch for {key}')
        if outcome == 'success':
            check(exit_path.is_file() and recorded_exit == 0, f'success suite without exit 0: {key}')
    overall = all(results[suite['key']]['passed'] for suite in SUITES)
    check(summary.get('overall_passed') is overall and ci.get('overall_passed') is overall,
          'overall_passed mismatch')
    expected_status = 'passed' if overall else 'failed'
    check(summary.get('status') == expected_status and ci.get('status') == expected_status,
          'status mismatch')
    if require_pass:
        failed = [suite['key'] for suite in SUITES if not results[suite['key']]['passed']]
        check(not failed, f'required pass not met: {failed}')

    cli = results['cli_tests']
    print('verify-macos-cli-suite: OK', f'artifact={expected_artifact}',
          f'run={run_id}/{attempt}', f'overall={expected_status}',
          f"cli_tests={cli.get('pass_count')}/{cli.get('skip_count')}/{cli.get('fail_count')}"
          f" expect={cli.get('expect_calls')}",
          f"focused={results['focused'].get('pass_count')}/{results['focused'].get('fail_count')}")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', required=True)
    parser.add_argument('--require-pass', action='store_true')
    args = parser.parse_args()
    try:
        return verify(P(args.receipt).resolve(), args.require_pass)
    except AssertionError as error:
        print(f'verify-macos-cli-suite: FAILED: {error}', file=sys.stderr)
        return 1


if __name__ == '__main__':
    raise SystemExit(main())
