"""Collect bounded 23C-MACOS-CLI-SUITE receipt evidence and reject secrets or oversize files."""
import argparse
import datetime
import hashlib
import json
import os
import pathlib
import platform
import re
import shutil
import subprocess
import sys

P = pathlib.Path
MAX_BYTES = 1024 * 1024
HEAD_BYTES = 256 * 1024
TAIL_BYTES = 512 * 1024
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
TRACKED_FILES = [
    '.github/workflows/macos-cli-suite.yml',
    'bun.lock',
    'package.json',
    'tsconfig.json',
    'cli/ts/package.json',
    'docs/DevDocs/assets/23c/entry-20261215/cli-suite/macos-v1/finalize-macos-cli-suite.py',
    'docs/DevDocs/assets/23c/entry-20261215/cli-suite/macos-v1/verify-macos-cli-suite.py',
]


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha_file(path):
    return sha_bytes(P(path).read_bytes())


def write_json(path, value):
    P(path).write_text(json.dumps(value, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')


def find_repo():
    here = P(__file__).resolve().parent
    for candidate in [here, *here.parents]:
        if (candidate / '.github' / 'workflows').is_dir():
            return candidate
    return None


def command_text(argv):
    try:
        result = subprocess.run(argv, capture_output=True, text=True, timeout=20)
        return (result.stdout or result.stderr).strip() or None
    except (OSError, subprocess.SubprocessError):
        return None


def file_identity(root, relative):
    if root is None:
        return None
    path = root / relative
    if not path.is_file():
        return None
    return dict(path=relative, bytes=path.stat().st_size, sha256=sha_file(path))


def secret_hit(data):
    return any(pattern.search(data) for pattern in SECRET_PATTERNS)


def key_name(path):
    return any(token in path.name for token in ['server-key', 'untrusted-key']) or path.suffix == '.pk8'


def truncate_log(path, data, rel):
    size = len(data)
    original_sha = sha_bytes(data)
    head = data[:HEAD_BYTES]
    tail = data[-TAIL_BYTES:]
    newline = head.rfind(b'\n')
    if newline > len(head) // 2:
        head = head[:newline + 1]
    newline = tail.find(b'\n')
    if 0 <= newline < len(tail) // 2:
        tail = tail[newline + 1:]
    marker = (
        f'\n{MARKER_PREFIX.decode()} original_bytes={size} original_sha256={original_sha} '
        f'kept_head_bytes={len(head)} kept_tail_bytes={len(tail)} '
        f'omitted_middle_bytes={size - len(head) - len(tail)} ...]\n'
    ).encode('ascii')
    bounded = head + marker + tail
    if len(bounded) >= MAX_BYTES:
        raise RuntimeError(f'truncated log still too large: {rel} ({len(bounded)} bytes)')
    path.write_bytes(bounded)
    return dict(
        path=rel,
        reason='truncated-head-tail',
        original_bytes=size,
        original_sha256=original_sha,
        final_bytes=len(bounded),
        final_sha256=sha_bytes(bounded),
        kept_head_bytes=len(head),
        kept_tail_bytes=len(tail),
        omitted_middle_bytes=size - len(head) - len(tail),
        marker_prefix=MARKER_PREFIX.decode(),
    )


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


def read_exit(path):
    if not path.is_file():
        return None
    text = path.read_text(encoding='utf-8', errors='replace').strip()
    return int(text) if re.fullmatch(r'-?\d+', text) else None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', required=True)
    parser.add_argument('--repo')
    parser.add_argument('--artifact-name')
    for suite in SUITES:
        parser.add_argument('--' + suite['key'].replace('_', '-') + '-outcome', default='not_run')
    args = parser.parse_args()
    receipt = P(args.receipt).resolve()
    receipt.mkdir(parents=True, exist_ok=True)
    (receipt / 'setup').mkdir(parents=True, exist_ok=True)
    (receipt / 'logs').mkdir(parents=True, exist_ok=True)
    repo = P(args.repo).resolve() if args.repo else find_repo()
    quarantine = receipt.parent / (receipt.name + '-quarantine')
    omitted, problems = [], []

    for path in sorted(p for p in receipt.rglob('*') if p.is_file()):
        rel = path.relative_to(receipt).as_posix()
        if rel == 'index.json':
            continue
        size = path.stat().st_size
        truncatable = rel.startswith('logs/') or path.suffix in {'.log', '.txt'}
        if size >= MAX_BYTES and not truncatable:
            data = b''
            target = quarantine / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
            path.unlink()
            omitted.append(dict(path=rel, reason='exceeds-1MiB', bytes=size, sha256=sha_file(target)))
            problems.append(f'non-log file exceeds 1MiB: {rel} ({size} bytes)')
            continue
        data = path.read_bytes()
        if key_name(path) or secret_hit(data):
            target = quarantine / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
            path.unlink()
            omitted.append(dict(path=rel, reason='secret-or-key-material', bytes=size, sha256=sha_bytes(data)))
            problems.append(f'secret or key material rejected: {rel}')
            continue
        if size >= MAX_BYTES:
            omitted.append(truncate_log(path, data, rel))

    results = {}
    for suite in SUITES:
        key = suite['key']
        log_path = receipt / suite['log']
        exit_path = receipt / suite['exit']
        outcome = getattr(args, key + '_outcome') or 'not_run'
        exit_code = read_exit(exit_path)
        entry = dict(outcome=outcome, exit=exit_code, log=None, log_bytes=None,
                     log_sha256=None, log_truncated=False)
        if log_path.is_file():
            data = log_path.read_bytes()
            entry.update(log=suite['log'], log_bytes=len(data), log_sha256=sha_bytes(data),
                         log_truncated=any(item['path'] == suite['log'] for item in omitted))
            if suite['kind'] == 'tests':
                entry.update(parse_bun_counts(data.decode('utf-8', errors='replace')))
        results[key] = entry

    for suite in SUITES:
        entry = results[suite['key']]
        ok = entry['outcome'] == 'success' and entry['exit'] == 0 and entry['log'] is not None
        if suite['kind'] == 'tests':
            ok = ok and entry.get('fail_count') == 0 and entry.get('pass_count') is not None
        entry['passed'] = ok
    overall_passed = all(results[suite['key']]['passed'] for suite in SUITES)

    host = dict(
        platform=sys.platform,
        system=platform.system(),
        machine=platform.machine(),
        release=platform.release(),
        python=platform.python_version(),
        uname=command_text(['uname', '-a']),
        sw_vers=command_text(['sw_vers']),
        mac_ver=list(platform.mac_ver()),
    )
    tools = {name: command_text(argv) for name, argv in {
        'bun': ['bun', '--version'],
        'python3': ['python3', '--version'],
        'git': ['git', '--version'],
        'bash': ['bash', '--version'],
        'zsh': ['zsh', '--version'],
        'fish': ['fish', '--version'],
        'clang': ['clang', '--version'],
        'rustc': ['rustc', '--version'],
        'cargo': ['cargo', '--version'],
    }.items()}
    materials = {key: file_identity(repo, rel) for key, rel in {
        'workflow': TRACKED_FILES[0],
        'bun_lock': TRACKED_FILES[1],
        'package_json': TRACKED_FILES[2],
        'tsconfig': TRACKED_FILES[3],
        'cli_package_json': TRACKED_FILES[4],
        'finalize_script': TRACKED_FILES[5],
        'verify_script': TRACKED_FILES[6],
    }.items()}

    summary = dict(
        schema_version=1,
        batch='23C-MACOS-CLI-SUITE',
        created_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),
        workflow=os.environ.get('GITHUB_WORKFLOW'),
        run_id=os.environ.get('GITHUB_RUN_ID'),
        run_attempt=os.environ.get('GITHUB_RUN_ATTEMPT'),
        sha=os.environ.get('GITHUB_SHA'),
        ref=os.environ.get('GITHUB_REF'),
        event=os.environ.get('GITHUB_EVENT_NAME'),
        host=host,
        tools=tools,
        outcomes={key: results[key]['outcome'] for key in results},
        results=results,
        overall_passed=overall_passed,
        status='passed' if overall_passed else 'failed',
        omitted=[dict(path=item['path'], reason=item['reason']) for item in omitted],
        problems=problems,
        release_authorized=False,
    )
    write_json(receipt / 'summary.json', summary)

    ci = dict(
        schema_version=1,
        created_at=summary['created_at'],
        workflow=summary['workflow'],
        repository=os.environ.get('GITHUB_REPOSITORY'),
        run_id=summary['run_id'],
        run_attempt=summary['run_attempt'],
        job=os.environ.get('GITHUB_JOB'),
        sha=summary['sha'],
        ref=summary['ref'],
        event=summary['event'],
        runner=dict(
            os=os.environ.get('RUNNER_OS'),
            arch=os.environ.get('RUNNER_ARCH'),
            image_os=os.environ.get('ImageOS'),
            image_version=os.environ.get('ImageVersion'),
        ),
        host=host,
        tools=tools,
        outcomes=summary['outcomes'],
        exit_codes={key: results[key]['exit'] for key in results},
        results=results,
        overall_passed=overall_passed,
        status=summary['status'],
        materials=materials,
        artifact=dict(
            name=args.artifact_name or (
                f"macos-cli-suite-{os.environ.get('GITHUB_RUN_ID')}-{os.environ.get('GITHUB_RUN_ATTEMPT')}"
                if os.environ.get('GITHUB_RUN_ID') else None),
            max_single_file_bytes=MAX_BYTES,
            secret_scan='private-key and GitHub token patterns',
            retention_days=30,
        ),
        summary=dict(path='summary.json', bytes=(receipt / 'summary.json').stat().st_size,
                     sha256=sha_file(receipt / 'summary.json')),
        omitted=omitted,
        problems=problems,
        release_authorized=False,
    )
    write_json(receipt / 'ci.json', ci)
    if omitted:
        write_json(receipt / 'omitted.json', dict(schema_version=1, omitted=omitted))

    files = []
    for path in sorted(p for p in receipt.rglob('*') if p.is_file()):
        rel = path.relative_to(receipt).as_posix()
        if rel == 'index.json':
            continue
        size = path.stat().st_size
        if size >= MAX_BYTES:
            problems.append(f'file still >= 1MiB after finalize: {rel} ({size} bytes)')
        files.append(dict(path=rel, bytes=size, sha256=sha_file(path)))
    write_json(receipt / 'index.json', dict(schema_version=1, files=files))
    print('finalize-macos-cli-suite:', len(files), 'files; omitted', len(omitted),
          'problems', len(problems), 'overall', summary['status'])
    for key in results:
        entry = results[key]
        counts = ''
        if 'pass_count' in entry:
            counts = f" pass={entry.get('pass_count')} skip={entry.get('skip_count')} fail={entry.get('fail_count')} expect={entry.get('expect_calls')}"
        print(f"  {key}: outcome={entry['outcome']} exit={entry['exit']} passed={entry['passed']}{counts}")
    if problems:
        for item in problems:
            print('PROBLEM:', item, file=sys.stderr)
        raise SystemExit(1)


if __name__ == '__main__':
    main()
