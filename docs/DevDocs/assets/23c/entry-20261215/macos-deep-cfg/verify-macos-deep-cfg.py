"""Independently verify 23C-MACOS-DEEP-CFG probe receipts.

Re-checks raw logs, process sampling, cache/old-artifact protections, identity,
128x/64MiB IR growth, byte-exact runtime output and bounded/secret-free receipt.
Enforces frozen per-sample outcomes: wide-16/deep-8/deep-24 must succeed and
repeat, nested-loops must reject OBF-008/zero-changed, condition-empty must
reject OBF-007/ir-growth-or-size, and plain builds must always succeed.
Never treats a local verify as macOS execution evidence.
"""
import argparse, collections, gzip, hashlib, json, pathlib, re
P = pathlib.Path
POLICY = '23c-128x-64MiB-300s-1GiB-v1'
MAX_IR_BYTES = 64 * 1024 * 1024
MAX_IR_GROWTH = 128
MAX_BUILD_WALL = 300
MAX_FILE_BYTES = 1024 * 1024
OLD_SENTINEL = b'23c deep-cfg previous executable\n'
EXPECTED_SAMPLES = [
    dict(name='wide-16', bytes=805, sha256='8038c1112f4c3fc0e41365250e9876ef2804c99f0626170959809b1a63fe64b2',
         stdout=b'1\n0\n136\n'),
    dict(name='deep-8', bytes=804, sha256='210b4e1ed33fbf274cea2fc8fea6e6e47c90534dd87a1c43375c0104a370c90d',
         stdout=b'1\n0\n1\n'),
    dict(name='deep-24', bytes=4452, sha256='5a5e5f2568938254a3d58f337ddb3b1e253211a646530ca525c1566e79955337',
         stdout=b'1\n0\n1\n'),
    dict(name='nested-loops', bytes=171, sha256='6c95abfa578044058f09153a1cc29dad7fcf2deadfd3786e8534c19d44cc891f',
         stdout=b'6\n'),
    dict(name='condition-empty', bytes=41, sha256='da42fd07be57b065f4df2a3c50903d760f34e97bb3a239da892fb5ba7ca4072e',
         stdout=b''),
]
ALLOWED_REJECTIONS = {
    'X11-CLI-OBF-007': ['ir-growth-or-size'],
    'X11-CLI-OBF-008': ['zero-changed'],
}
EXPECTED_OUTCOMES = {
    'wide-16': dict(status='success', repeat=True, code=None, stage=None),
    'deep-8': dict(status='success', repeat=True, code=None, stage=None),
    'deep-24': dict(status='success', repeat=True, code=None, stage=None),
    'nested-loops': dict(status='rejected', repeat=False, code='X11-CLI-OBF-008', stage='zero-changed'),
    'condition-empty': dict(status='rejected', repeat=False, code='X11-CLI-OBF-007', stage='ir-growth-or-size'),
}
IMMUTABLE_MANIFEST_KEYS = ['schema_version', 'llvm', 'host', 'source_commit', 'source_tree',
                           'source_manifest_sha256', 'patches', 'abi', 'manifest_variant',
                           'parameters_version', 'applied_content_tree_sha256']


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha_file(path):
    return sha_bytes(P(path).read_bytes())


def plugin_dir():
    return P(__file__).resolve().parent


def find_repo():
    for candidate in [plugin_dir(), *plugin_dir().parents]:
        if (candidate / 'core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json').is_file():
            return candidate
    raise SystemExit('cannot locate repository root')


def canonical(data):
    return ('\n'.join('source_filename = "xiao-obfuscation"' if line.startswith('source_filename =') else line
                      for line in data.decode().splitlines() if not line.startswith('; ModuleID =')) + '\n').encode()


def main_block(embedded):
    main, inside = [], False
    for line in embedded.splitlines():
        if line.startswith(b'define ') and b' @main(' in line:
            inside = True
        if inside:
            main.append(line)
        if inside and line == b'}':
            inside = False
    return b'\n'.join(main) + b'\n'


def validate_rejection(row):
    assert row['status'] == 'rejected' and row['repeat'] is False, row['case']
    assert row['exit'] not in (0, None), row['case']
    assert row['code'] in ALLOWED_REJECTIONS and row['stage'] in ALLOWED_REJECTIONS[row['code']], \
        (row['case'], row['code'], row['stage'])
    assert all(row[key] for key in ['old_preserved', 'no_new_ir', 'no_success_cache']), row['case']
    assert row['cache_entries_before'] == [] and row['cache_entries_after'] == [], row['case']
    assert row['orphans'] == [] and row['harness_timeout'] is False, row['case']
    assert row.get('runtime_exit') is None and row.get('identity_sha256') is None, row['case']
    assert row['old_exe_sha256'] == sha_bytes(OLD_SENTINEL), row['case']


def verify_snapshots(row, case_dir):
    meta = row.get('snapshots', {})
    files = sorted(path.name[:-3] for path in case_dir.glob('*.gz') if path.name != 'rss-samples.jsonl.gz')
    assert files == sorted(meta), (row['case'], files, sorted(meta))
    for filename, info in meta.items():
        data = gzip.decompress((case_dir / (filename + '.gz')).read_bytes())
        assert len(data) == info['bytes'] and sha_bytes(data) == info['sha256'], (row['case'], filename)
        assert info['scope'], (row['case'], filename)


def verify_rss(row, case_dir):
    text = gzip.decompress((case_dir / 'rss-samples.jsonl.gz').read_bytes()).decode('utf-8')
    samples = [json.loads(line) for line in text.splitlines() if line.strip()]
    assert len(samples) == row['sample_count'], row['case']
    assert max((sample['tree_rss'] for sample in samples), default=None) == row['sampled_tree_peak_rss'], row['case']
    actual_max = max((b['seconds'] - a['seconds'] for a, b in zip(samples, samples[1:])), default=None)
    if actual_max is not None:
        assert abs(actual_max - row['actual_max_interval_seconds']) < 1e-6, row['case']
    peaks = {}
    for sample in samples:
        assert abs(sum(p['rss_bytes'] for p in sample['processes']) - sample['tree_rss']) < 1e-6, row['case']
        for process in sample['processes']:
            key = (process['pid'], process['start_time'])
            peaks[key] = max(peaks.get(key, 0), process['rss_bytes'])
    recorded = {(p['pid'], p['start_time']): p['peak_rss'] for p in row['process_peaks']}
    assert recorded == peaks, row['case']
    assert isinstance(row['sampling_errors'], list), row['case']


def verify_identity(row, case_dir, materials, manifest):
    identity_path = case_dir / 'identity.json'
    assert identity_path.is_file(), row['case']
    assert sha_file(identity_path) == row['identity_sha256'], row['case']
    identity = json.loads(identity_path.read_text(encoding='utf-8'))
    assert identity['domain'] == 'xiao.obfuscation.v1'
    assert identity['target'].startswith('triple=aarch64-apple-darwin;'), identity.get('target')
    assert identity['budget_policy'] == POLICY and identity['tools']['budget'] == POLICY
    assert identity['core_sha256'] == materials['core']['sha256'], row['case']
    assert identity['config'] == dict(passes=['sub', 'bcf', 'fla'], schema_version=1, seed='1')
    assert identity['optimization'] == 0
    assert collections.Counter((entry['role'], entry['sha256']) for entry in identity['tools']['files']) == \
        collections.Counter((entry['role'], entry['sha256']) for entry in manifest['files'])
    archives = [entry['sha256'] for entry in identity['runtime_link_inputs']['archives']]
    assert materials['runtime']['sha256'] in archives, (row['case'], materials['runtime']['sha256'], archives)
    counts = {entry['pass']: sum(f['transformations'] for f in entry['functions'])
              for entry in identity['report']['passes']}
    assert list(counts) == ['sub', 'bcf', 'fla'] and all(value > 0 for value in counts.values()), counts
    assert counts == row['counts'], (row['case'], counts, row['counts'])
    assert {entry['pass']: len(entry['changed_functions']) for entry in identity['report']['passes']} == \
        row['changed_functions'], row['case']
    assert row['identity_config'] == identity['config'] and row['budget_policy'] == POLICY
    assert row['core_sha256'] == identity['core_sha256'] and row['target'] == identity['target']
    return identity


def verify_ir(row, case_dir, identity):
    for name in ['input.ll', 'obfuscated.ll', 'embedded.ll']:
        assert (case_dir / (name + '.gz')).is_file(), (row['case'], name)
    input_ir = gzip.decompress((case_dir / 'input.ll.gz').read_bytes())
    obfuscated = gzip.decompress((case_dir / 'obfuscated.ll.gz').read_bytes())
    embedded = gzip.decompress((case_dir / 'embedded.ll.gz').read_bytes())
    final = canonical(obfuscated) + main_block(embedded)
    assert sha_bytes(final) == identity['final_ir_sha256'], row['case']
    assert sha_bytes(input_ir) == identity['source_ir_sha256'], row['case']
    ir = row['ir']
    assert ir['input_bytes'] == len(input_ir) and ir['final_bytes'] == len(final), row['case']
    assert abs(ir['growth'] - len(final) / len(input_ir)) < 1e-9, row['case']
    assert ir['final_sha256'] == sha_bytes(final) and ir['matches_identity'] is True, row['case']
    assert len(final) <= MAX_IR_BYTES and len(final) <= len(input_ir) * MAX_IR_GROWTH, row['case']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', required=True)
    parser.add_argument('--repo')
    parser.add_argument('--manifest')
    parser.add_argument('--output')
    args = parser.parse_args()
    receipt = P(args.receipt).resolve()
    repo = P(args.repo).resolve() if args.repo else find_repo()
    probe = receipt / 'probe'
    summary_path = receipt / 'macos-deep-cfg.json'
    assert summary_path.is_file(), ('missing summary', str(summary_path))
    summary = json.loads(summary_path.read_text(encoding='utf-8'))
    assert summary['complete'] is True and summary['release_authorized'] is False
    assert summary['schema_version'] == 1 and summary['policy'] == POLICY
    host = summary['host']
    assert host['platform'] == 'darwin' and host['machine'] == 'arm64', host
    manifest_path = P(args.manifest).resolve() if args.manifest else (
        receipt / 'setup' / 'compiled-macos-manifest.json'
        if (receipt / 'setup' / 'compiled-macos-manifest.json').is_file()
        else repo / 'core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json')
    assert manifest_path.is_file(), ('missing manifest', str(manifest_path))
    template_path = repo / 'core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json'
    manifest = json.loads(manifest_path.read_text(encoding='utf-8'))
    template = json.loads(template_path.read_text(encoding='utf-8'))
    assert summary['materials']['manifest']['sha256'] == sha_file(manifest_path), 'manifest digest mismatch'
    assert summary['materials']['manifest_files'] == manifest['files']
    assert manifest.get('build_state') == 'ready' and manifest.get('manifest_variant') == '23b-observer-v1'
    assert manifest.get('parameters_version') == 1
    for key in IMMUTABLE_MANIFEST_KEYS:
        assert manifest.get(key) == template.get(key), (key, manifest.get(key), template.get(key))
    roles = {entry['role'] for entry in manifest['files']}
    assert {'plugin', 'linker', 'clang', 'llvm-as', 'llc', 'opt', 'formula-closure'}.issubset(roles), roles
    assert isinstance(manifest.get('http_link_inputs'), list) and isinstance(manifest.get('link_directories'), list)
    for entry in manifest['files']:
        assert entry['path'] and len(entry['sha256']) == 64, entry
    materials = summary['materials']
    for key in ['core', 'runtime']:
        assert isinstance(materials[key]['sha256'], str) and len(materials[key]['sha256']) == 64, key
        assert materials[key]['bytes'] > 0, key
    assert materials['core']['sha256'] != materials['runtime']['sha256']
    assert probe.is_dir(), 'missing probe directory'
    probe_files = sorted(path for path in probe.rglob('*') if path.is_file())
    for path in probe_files:
        rel = path.relative_to(receipt).as_posix()
        assert path.stat().st_size < MAX_FILE_BYTES, ('probe file >= 1MiB', rel, path.stat().st_size)
        assert not any(token in path.name for token in ['server-key', 'untrusted-key']) and path.suffix != '.pk8', rel
        assert b'PRIVATE KEY-----' not in path.read_bytes(), ('private key material', rel)
    for path in sorted(p for p in receipt.rglob('*') if p.is_file() and p not in probe_files):
        rel = path.relative_to(receipt).as_posix()
        assert not any(token in path.name for token in ['server-key', 'untrusted-key']) and path.suffix != '.pk8', rel
        with path.open('rb') as handle:
            head = handle.read(2 * MAX_FILE_BYTES)
        assert b'PRIVATE KEY-----' not in head, ('private key material', rel)
        if path.suffix == '.json' or rel in ['ci.json', 'verification.json', 'index.json', 'omitted.json']:
            assert path.stat().st_size < MAX_FILE_BYTES, ('JSON file >= 1MiB', rel, path.stat().st_size)
    expected = {sample['name']: sample for sample in EXPECTED_SAMPLES}
    assert len(expected) == 5 and len(summary['samples']) == 5
    assert set(EXPECTED_OUTCOMES) == set(expected), (sorted(EXPECTED_OUTCOMES), sorted(expected))
    assert [item['name'] for item in summary['samples']] == [sample['name'] for sample in EXPECTED_SAMPLES]
    for item in summary['samples']:
        check = expected[item['name']]
        assert item['bytes'] == check['bytes'] and item['sha256'] == check['sha256'], item['name']
        assert item['expected_plain_exit'] == 0 and item['expected_plain_stdout_hex'] == check['stdout'].hex()
        assert item['expected_plain_stderr_hex'] == ''
        source_copy = probe / 'sources' / (item['name'] + '.xiao')
        assert source_copy.is_file(), item['name']
        data = source_copy.read_bytes()
        assert len(data) == check['bytes'] and sha_bytes(data) == check['sha256'], item['name']
    records = summary['records']
    by_case = {}
    for row in records:
        assert row['case'] not in by_case, ('duplicate case', row['case'])
        by_case[row['case']] = row
    expected_cases = set()
    for sample in EXPECTED_SAMPLES:
        expected_cases.add(sample['name'] + '-plain')
        expected_cases.add(sample['name'] + '-triple')
        if EXPECTED_OUTCOMES[sample['name']]['repeat']:
            expected_cases.add(sample['name'] + '-triple-repeat')
    assert set(by_case) == expected_cases, (sorted(set(by_case) ^ expected_cases))
    sample_outcomes = {}
    for sample in EXPECTED_SAMPLES:
        name = sample['name']
        expectation = EXPECTED_OUTCOMES[name]
        plain = by_case[name + '-plain']
        triple = by_case[name + '-triple']
        repeat = by_case.get(name + '-triple-repeat')
        for row in [plain, triple] + ([repeat] if repeat else []):
            case_dir = probe / row['case']
            assert case_dir.is_dir(), row['case']
            assert row['finished'] is True and row['source'] == name and row['source_sha256'] == sample['sha256']
            assert row['wall_seconds'] <= MAX_BUILD_WALL, (row['case'], row['wall_seconds'])
            assert row['harness_timeout'] is False and row['orphans'] == [], row['case']
            cli_stdout = (case_dir / 'cli.stdout.log').read_bytes()
            assert (case_dir / 'cli.stderr.log').is_file(), row['case']
            assert json.loads(cli_stdout) == row['response'], row['case']
            verify_snapshots(row, case_dir)
            verify_rss(row, case_dir)
            if row['repeat']:
                assert '-fla' in row['argv'] and '-bcf' in row['argv'] and '-sub' in row['argv']
                assert '--obf-seed' in row['argv'] and '--emit-llvm' not in row['argv']
            elif row['passes']:
                assert '-fla' in row['argv'] and '-bcf' in row['argv'] and '-sub' in row['argv']
                assert '--obf-seed' in row['argv'] and '--emit-llvm' not in row['argv']
            else:
                assert '--emit-llvm' in row['argv'] and '-fla' not in row['argv'] and '--obf-seed' not in row['argv']
            assert '-O0' in row['argv'] and '--json' in row['argv']
        # plain
        assert plain['status'] == 'success' and plain['passes'] is False and plain['repeat'] is False, \
            ('plain build must succeed', name, plain['status'], plain.get('code'), plain.get('stage'))
        assert plain['exit'] == 0 and plain['code'] is None and plain['runtime_exit'] == 0
        assert plain['runtime_harness_timeout'] is False and plain['runtime_orphans'] == []
        assert plain['stdout_hex'] == sample['stdout'].hex() and plain['stderr_hex'] == ''
        case_dir = probe / plain['case']
        assert (case_dir / 'run.stdout.log').read_bytes() == sample['stdout']
        assert (case_dir / 'run.stderr.log').read_bytes() == b''
        assert not (case_dir / 'identity.json').exists()
        assert plain['old_preserved'] is False and plain['old_exe_sha256'] == sha_bytes(OLD_SENTINEL)
        assert plain['artifact_sha256_after'] == plain['exe_sha256'] != plain['old_exe_sha256']
        assert plain['no_new_ir'] is True
        plain_ir = case_dir / 'plain.ll'
        assert plain_ir.is_file() and plain['plain_ir']['bytes'] == plain_ir.stat().st_size
        assert plain['plain_ir']['sha256'] == sha_file(plain_ir)
        assert plain['sample_count'] > 0 and plain['bun_processes'] and plain['rss_sampled_within_1GiB'] is True
        ir_growth = None
        # triple
        case_dir = probe / triple['case']
        assert triple['repeat'] is False
        assert triple['status'] == expectation['status'], \
            ('sample outcome mismatch', name, expectation['status'], triple['status'], triple.get('code'), triple.get('stage'))
        if expectation['status'] == 'rejected':
            assert expectation['repeat'] is False and expectation['code'], (name, expectation)
            assert triple['code'] == expectation['code'] and triple['stage'] == expectation['stage'], \
                ('sample rejection mismatch', name, expectation['code'], expectation['stage'],
                 triple['code'], triple['stage'])
            validate_rejection(triple)
            error = triple['response'].get('error') or {}
            assert error.get('code') == triple['code'] and error.get('phase') == triple['stage'], triple['case']
            assert not (case_dir / 'identity.json').exists() and not (case_dir / 'run.stdout.log').exists()
            assert not (case_dir / 'run.stderr.log').exists()
            assert 'runtime_exit' not in triple or triple['runtime_exit'] is None
            assert repeat is None, (name, 'repeat must not run after rejection')
        else:
            assert expectation['status'] == 'success' and expectation['repeat'] is True, (name, expectation)
            assert triple['status'] == 'success'
            assert triple['exit'] == 0 and triple['code'] is None and triple['response']['exit_code'] == 0
            assert triple['runtime_exit'] == 0 and triple['runtime_harness_timeout'] is False
            assert triple['runtime_orphans'] == []
            assert triple['stdout_hex'] == sample['stdout'].hex() and triple['stderr_hex'] == ''
            assert (case_dir / 'run.stdout.log').read_bytes() == sample['stdout']
            assert (case_dir / 'run.stderr.log').read_bytes() == b''
            assert triple['cache_hit'] is False and triple['cache_entries_before'] == []
            assert triple['cache_entries_after'] and triple['no_success_cache'] is False
            assert triple['old_preserved'] is False and triple['old_exe_sha256'] == sha_bytes(OLD_SENTINEL)
            assert triple['artifact_sha256_after'] == triple['exe_sha256'] != triple['old_exe_sha256']
            assert triple['no_new_ir'] is True and triple['semantic_equal'] is True
            assert triple['sample_count'] > 0 and triple['bun_processes'] and triple['rss_sampled_within_1GiB']
            identity = verify_identity(triple, case_dir, materials, manifest)
            verify_ir(triple, case_dir, identity)
            ir_growth = triple['ir']['growth']
            assert repeat is not None, (name, 'successful triple requires repeat cache-hit build')
            assert repeat['status'] == 'success' and repeat['repeat'] is True and repeat['passes'] is True
            assert repeat['exit'] == 0 and repeat['code'] is None and repeat['runtime_exit'] == 0
            assert repeat['runtime_harness_timeout'] is False and repeat['runtime_orphans'] == []
            assert repeat['stdout_hex'] == sample['stdout'].hex() and repeat['stderr_hex'] == ''
            repeat_dir = probe / repeat['case']
            assert (repeat_dir / 'run.stdout.log').read_bytes() == sample['stdout']
            assert (repeat_dir / 'run.stderr.log').read_bytes() == b''
            assert repeat['cache_hit'] is True and repeat['cache_entries_before']
            assert repeat['cache_entries_after'] == repeat['cache_entries_before']
            assert repeat['old_preserved'] is False and repeat['old_exe_sha256'] == sha_bytes(OLD_SENTINEL)
            assert repeat['artifact_sha256_after'] == repeat['exe_sha256'] == triple['exe_sha256']
            assert repeat['no_new_ir'] is True and repeat['repeat_equal'] is True
            repeat_identity = json.loads((repeat_dir / 'identity.json').read_text(encoding='utf-8'))
            assert repeat_identity == identity, (name, 'repeat identity differs')
            assert sha_file(repeat_dir / 'identity.json') == repeat['identity_sha256']
        sample_outcomes[name] = dict(
            plain='success', triple=triple['status'], triple_code=triple['code'],
            triple_stage=triple['stage'], repeated=repeat is not None,
            ir_growth=ir_growth, wall_seconds=triple['wall_seconds'],
            sampled_tree_peak_rss=triple['sampled_tree_peak_rss'])
    counts = collections.Counter(row['status'] for row in records)
    assert summary['outcomes'] == dict(counts), (summary['outcomes'], dict(counts))
    assert summary['successes'] == counts.get('success', 0) and summary['rejections'] == counts.get('rejected', 0)
    assert counts.get('failed', 0) == 0
    result = dict(
        schema_version=1, complete=True, policy=POLICY,
        samples=len(EXPECTED_SAMPLES), builds=len(records), successes=counts.get('success', 0),
        rejections=counts.get('rejected', 0), sample_outcomes=sample_outcomes,
        materials=dict(core_sha256=materials['core']['sha256'], runtime_sha256=materials['runtime']['sha256'],
                       manifest_sha256=materials['manifest']['sha256']),
        compiled_manifest_sha256=sha_file(manifest_path),
        host=host, receipt_files_bounded=True, private_key_scan='clean',
        release_authorized=False,
        scope='independent receipt verification only; macOS execution is not re-run locally')
    if args.output:
        out = P(args.output).resolve()
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(result, indent=2) + '\n', encoding='utf-8')
    print('verify-macos-deep-cfg: OK', result['builds'], 'builds', result['successes'], 'success',
          result['rejections'], 'rejected')


if __name__ == '__main__':
    main()
