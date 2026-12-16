"""Actual Bun CLI macOS arm64 deep/wide/nested CFG stress probe.

Plain and O0 three-pass builds over deterministic stress sources copied from
perf-128-revalidation. Each fixed sample has a frozen outcome expectation
(three sample builds must succeed and repeat; nested-loops/condition-empty must
reject with their exact code/stage). Environment/timeout stages are failures,
not sample outcomes. Successful builds must satisfy identity, 128x/64MiB, cache
and runtime checks.
"""
import argparse, collections, gzip, hashlib, importlib.util, json, os, pathlib, platform, shutil, signal, subprocess, sys, threading, time
P = pathlib.Path
POLICY = '23c-128x-64MiB-300s-1GiB-v1'
MAX_IR_BYTES = 64 * 1024 * 1024
MAX_IR_GROWTH = 128
MAX_BUILD_WALL = 300
HARNESS_TIMEOUT = 380
RUN_TIMEOUT = 30
MAX_OBSERVED_BYTES = 64 * 1024 * 1024
OLD_SENTINEL = b'23c deep-cfg previous executable\n'
POLL_SECONDS = 0.05
SAMPLES = [
    dict(name='wide-16', shape='sequential wide branch chain (16)', bytes=805,
         sha256='8038c1112f4c3fc0e41365250e9876ef2804c99f0626170959809b1a63fe64b2', stdout=b'1\n0\n136\n'),
    dict(name='deep-8', shape='nested conditional depth 8', bytes=804,
         sha256='210b4e1ed33fbf274cea2fc8fea6e6e47c90534dd87a1c43375c0104a370c90d', stdout=b'1\n0\n1\n'),
    dict(name='deep-24', shape='nested conditional depth 24', bytes=4452,
         sha256='5a5e5f2568938254a3d58f337ddb3b1e253211a646530ca525c1566e79955337', stdout=b'1\n0\n1\n'),
    dict(name='nested-loops', shape='nested loops with branch', bytes=171,
         sha256='6c95abfa578044058f09153a1cc29dad7fcf2deadfd3786e8534c19d44cc891f', stdout=b'6\n'),
    dict(name='condition-empty', shape='empty-output conditional (real growth refusal)', bytes=41,
         sha256='da42fd07be57b065f4df2a3c50903d760f34e97bb3a239da892fb5ba7ca4072e', stdout=b''),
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
assert set(EXPECTED_OUTCOMES) == {sample['name'] for sample in SAMPLES}
for _expected in EXPECTED_OUTCOMES.values():
    if _expected['status'] == 'rejected':
        assert _expected['stage'] in ALLOWED_REJECTIONS[_expected['code']]


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha_file(path):
    return sha_bytes(P(path).read_bytes())


def write_json(path, value):
    path = P(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(path.suffix + '.tmp')
    tmp.write_text(json.dumps(value, indent=2) + '\n', encoding='utf-8')
    tmp.replace(path)


def canonical(data):
    return ('\n'.join('source_filename = "xiao-obfuscation"' if line.startswith('source_filename =') else line
                      for line in data.decode().splitlines() if not line.startswith('; ModuleID =')) + '\n').encode()


def main_block(embedded):
    main = []
    inside = False
    for line in embedded.splitlines():
        if line.startswith(b'define ') and b' @main(' in line:
            inside = True
        if inside:
            main.append(line)
        if inside and line == b'}':
            inside = False
    return b'\n'.join(main) + b'\n'


def cache_entries(cache):
    return sorted(p.relative_to(cache).as_posix() for p in cache.rglob('*')) if cache.exists() else []


def parse_ps(text):
    rows = []
    for line in text.splitlines():
        fields = line.strip().split(None, 10)
        if len(fields) < 11:
            continue
        try:
            pgid, pid, ppid, rss = int(fields[0]), int(fields[1]), int(fields[2]), int(fields[3])
        except ValueError:
            continue
        rows.append(dict(pgid=pgid, pid=pid, ppid=ppid, rss_bytes=rss * 1024, state=fields[4],
                         start_time=' '.join(fields[5:10]), command=fields[10]))
    return rows


def sample_ps():
    result = subprocess.run(['/bin/ps', '-axo', 'pgid=,pid=,ppid=,rss=,stat=,lstart=,comm='],
                            capture_output=True, text=True, timeout=5)
    if result.returncode:
        raise RuntimeError(result.stderr)
    return parse_ps(result.stdout)


def descendants(rows, root, tracked):
    selected = {(pid, start) for pid, start in tracked
                if any(r['pid'] == pid and r['start_time'] == start for r in rows)}
    for row in rows:
        if row['pid'] == root and (not any(pid == root for pid, _ in tracked)
                                   or (root, row['start_time']) in tracked):
            selected.add((row['pid'], row['start_time']))
        if row['pgid'] == root:
            selected.add((row['pid'], row['start_time']))
    for _ in range(32):
        parents = {pid for pid, _ in selected}
        new = {(row['pid'], row['start_time']) for row in rows if row['ppid'] in parents}
        if new <= selected:
            break
        selected |= new
    tracked.update(selected)
    return [row for row in rows if (row['pid'], row['start_time']) in selected]


def find_orphans(root, tracked):
    time.sleep(0.2)
    rows = sample_ps()
    return [dict(pid=row['pid'], ppid=row['ppid'], pgid=row['pgid'], state=row['state'],
                 start_time=row['start_time'], command=row['command'])
            for row in rows
            if not row['state'].startswith('Z')
            and ((row['pid'], row['start_time']) in tracked or row['pgid'] == root)]


def observe_staging(cwd, seen, observed):
    for stage in cwd.glob('.xiao-obf-*'):
        try:
            files = list(stage.iterdir())
        except OSError:
            continue
        for path in files:
            if path.name not in ['input.ll', 'optimized.ll', 'obfuscated.ll', 'embedded.ll', 'report.json'] \
                    and not (path.name.startswith('xiao-obfuscated-') and path.suffix == '.o'):
                continue
            try:
                stat = path.stat()
                key = (stat.st_size, stat.st_mtime_ns)
                if seen.get(path) == key or stat.st_size > MAX_OBSERVED_BYTES:
                    continue
                data = path.read_bytes()
                seen[path] = key
                if data:
                    observed['backend.o' if path.suffix == '.o' else path.name] = data
            except OSError:
                pass


def validate_rejection(row):
    assert not row['repeat'], row
    assert row['exit'] not in (0, None), row
    assert row['code'] in ALLOWED_REJECTIONS and row['stage'] in ALLOWED_REJECTIONS[row['code']], \
        (row['code'], row['stage'])
    assert all(row[key] for key in ['old_preserved', 'no_new_ir', 'no_success_cache']), row
    assert row['cache_entries_before'] == [] and row['cache_entries_after'] == [], row
    assert row['orphans'] == [] and row['harness_timeout'] is False, row
    assert row.get('runtime_exit') is None and row.get('identity_sha256') is None, row


def validate_identity(identity, core_sha, runtime_sha, manifest):
    assert identity['domain'] == 'xiao.obfuscation.v1'
    assert identity['target'].startswith('triple=aarch64-apple-darwin;'), identity.get('target')
    assert identity['budget_policy'] == POLICY and identity['tools']['budget'] == POLICY
    assert identity['core_sha256'] == core_sha
    assert identity['config'] == dict(passes=['sub', 'bcf', 'fla'], schema_version=1, seed='1')
    assert identity['optimization'] == 0
    assert collections.Counter((entry['role'], entry['sha256']) for entry in identity['tools']['files']) == \
        collections.Counter((entry['role'], entry['sha256']) for entry in manifest['files'])
    archives = [entry['sha256'] for entry in identity['runtime_link_inputs']['archives']]
    assert runtime_sha in archives, (runtime_sha, archives)
    counts = {entry['pass']: sum(f['transformations'] for f in entry['functions'])
              for entry in identity['report']['passes']}
    assert list(counts) == ['sub', 'bcf', 'fla'] and all(value > 0 for value in counts.values()), counts
    return counts


def save_snapshots(case_dir, observed, complete_claim):
    meta = {}
    for filename, data in observed.items():
        target = case_dir / (filename + '.gz')
        with gzip.open(target, 'wb', compresslevel=9) as handle:
            handle.write(data)
        meta[filename] = dict(bytes=len(data), sha256=sha_bytes(data),
                              scope='last observed; only identity-matched success proves complete IR'
                              if complete_claim else 'last observed; rejected/incomplete, may race writer')
    return meta


def run_executable(out, case_dir, cwd, env):
    tracked, samples, errors = set(), [], []
    stop = threading.Event()
    start = time.perf_counter()
    with (case_dir / 'run.stdout.log').open('wb') as stdout, (case_dir / 'run.stderr.log').open('wb') as stderr:
        proc = subprocess.Popen([str(out)], cwd=cwd, env=env, stdout=stdout, stderr=stderr, start_new_session=True)
        def watch():
            while not stop.is_set():
                try:
                    processes = descendants(sample_ps(), proc.pid, tracked)
                    samples.append(dict(seconds=time.perf_counter() - start, processes=processes,
                                        tree_rss=sum(p['rss_bytes'] for p in processes)))
                except Exception as error:
                    errors.append(repr(error))
                stop.wait(POLL_SECONDS)
        thread = threading.Thread(target=watch, daemon=True)
        thread.start()
        timed_out = False
        try:
            exit_code = proc.wait(timeout=RUN_TIMEOUT)
        except subprocess.TimeoutExpired:
            timed_out = True
            os.killpg(proc.pid, signal.SIGKILL)
            exit_code = proc.wait()
        finally:
            wall = time.perf_counter() - start
            stop.set()
            thread.join(timeout=7)
    orphans = find_orphans(proc.pid, tracked)
    return dict(exit=exit_code, wall_seconds=wall, harness_timeout=timed_out, orphans=orphans,
                sample_count=len(samples), sampling_errors=errors)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-check', action='store_true')
    parser.add_argument('--self-check-output')
    for key in ['repo', 'core', 'runtime', 'sdk', 'manifest', 'work', 'receipt', 'summary']:
        parser.add_argument('--' + key)
    args = parser.parse_args()
    if args.self_check:
        fixture = ('1 10 1 12 S+ Tue Dec 15 10:00:00 2026 bun\n'
                   '1 11 10 8 R Tue Dec 15 10:00:01 2026 opt\n'
                   '2 12 1 99 S Tue Dec 15 10:00:02 2026 other')
        rows = parse_ps(fixture)
        tracked = set()
        found = descendants(rows, 10, tracked)
        assert sorted(row['pid'] for row in found) == [10, 11]
        assert sum(row['rss_bytes'] for row in found) == 20 * 1024
        reused = [dict(rows[1], start_time='new', ppid=1)]
        assert not descendants(reused, 999, tracked)
        base = dict(repeat=False, exit=2, code='X11-CLI-OBF-007', stage='ir-growth-or-size',
                    old_preserved=True, no_new_ir=True, no_success_cache=True,
                    cache_entries_before=[], cache_entries_after=[], orphans=[], harness_timeout=False)
        validate_rejection(base)
        validate_rejection(dict(base, code='X11-CLI-OBF-008', stage='zero-changed'))
        for key, value in [('old_preserved', False), ('no_new_ir', False), ('no_success_cache', False),
                           ('repeat', True), ('code', 'X11-CLI-OBF-002'),
                           ('stage', 'backend-or-link'), ('stage', 'time-or-memory-budget'),
                           ('stage', 'unsupported-skip'), ('orphans', [dict(pid=1)])]:
            bad = dict(base, **{key: value})
            try:
                validate_rejection(bad)
            except AssertionError:
                pass
            else:
                raise AssertionError('invalid rejection admitted: ' + key)
        assert EXPECTED_OUTCOMES['wide-16']['status'] == 'success' and EXPECTED_OUTCOMES['wide-16']['repeat'] is True
        assert EXPECTED_OUTCOMES['condition-empty']['stage'] == 'ir-growth-or-size'
        result = dict(self_check=True, parse_ps=True, descendants=True, rejection_contract=True,
                      outcome_expectations=True,
                      host=sys.platform + '/' + platform.machine(), macos_execution=False)
        if args.self_check_output:
            write_json(args.self_check_output, result)
        print(json.dumps(result))
        return
    if sys.platform != 'darwin' or platform.machine() != 'arm64':
        print('probe-macos-deep-cfg requires macOS arm64 (darwin/arm64); refusing to fabricate macOS evidence on '
              + sys.platform + '/' + platform.machine(), file=sys.stderr)
        raise SystemExit(2)
    for key in ['repo', 'core', 'runtime', 'sdk', 'manifest', 'work', 'receipt', 'summary']:
        assert getattr(args, key), 'missing --' + key
    repo = P(args.repo).resolve()
    work = P(args.work).resolve()
    receipt = P(args.receipt).resolve()
    summary_path = P(args.summary).resolve()
    source_dir = P(__file__).resolve().parent / 'sources'
    assert not any((parent / 'config.xiao').exists() for parent in [work, *work.parents])
    assert not work.exists() or not any(work.iterdir()), 'fresh isolated work root required'
    assert not summary_path.exists() and not receipt.exists(), 'fresh receipt/summary required'
    work.mkdir(parents=True, exist_ok=True)
    receipt.mkdir(parents=True, exist_ok=True)
    receipt.joinpath('sources').mkdir(exist_ok=True)
    manifest = json.loads(P(args.manifest).read_text(encoding='utf-8'))
    core_sha = sha_file(args.core)
    runtime_sha = sha_file(args.runtime)
    sdk = P(args.sdk).resolve()
    assert sdk.is_dir()
    spec = importlib.util.spec_from_file_location('helper', repo / 'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py')
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    cli = [shutil.which('bun'), str(repo / 'cli/ts/src/main.ts')]
    assert cli[0], 'bun must be discoverable'
    env = os.environ.copy()
    env.update(XIAO_CORE_PATH=str(P(args.core).resolve()), XIAO_RUNTIME_LIBRARY=str(P(args.runtime).resolve()),
               NO_COLOR='1', CARGO_BUILD_JOBS='2')
    for role, key in [('clang', 'XIAO_CLANG'), ('llvm-as', 'XIAO_LLVM_AS'), ('llc', 'XIAO_LLC'), ('opt', 'XIAO_OPT')]:
        env[key] = next(entry['path'] for entry in manifest['files'] if entry['role'] == role)
    source_records = []
    for sample in SAMPLES:
        origin = source_dir / (sample['name'] + '.xiao')
        data = origin.read_bytes()
        assert len(data) == sample['bytes'] and sha_bytes(data) == sample['sha256'], sample['name']
        shutil.copyfile(origin, receipt / 'sources' / origin.name)
        source_records.append(dict(name=sample['name'], shape=sample['shape'], bytes=len(data),
                                   sha256=sample['sha256'], expected_plain_exit=0,
                                   expected_plain_stdout_hex=sample['stdout'].hex(),
                                   expected_plain_stderr_hex=''))
    materials = dict(
        core=dict(path=str(P(args.core).resolve()), bytes=P(args.core).stat().st_size, sha256=core_sha),
        runtime=dict(path=str(P(args.runtime).resolve()), bytes=P(args.runtime).stat().st_size, sha256=runtime_sha),
        manifest=dict(path=str(P(args.manifest).resolve()), bytes=P(args.manifest).stat().st_size,
                      sha256=sha_file(args.manifest)),
        manifest_files=manifest['files'])
    rows = []
    host = dict(platform=sys.platform, machine=platform.machine(),
                uname=list(os.uname()) if hasattr(os, 'uname') else [], python=sys.version,
                mac_ver=list(platform.mac_ver()))
    def save(done=False):
        counts = collections.Counter(row.get('status') for row in rows)
        write_json(summary_path, dict(
            schema_version=1, scope='actual-xiao-build-cli O0 plain vs three-pass deep/wide/nested CFG stress; Darwin arm64',
            policy=POLICY, complete=done, records=rows, samples=source_records, host=host, materials=materials,
            allowed_rejections=ALLOWED_REJECTIONS, outcomes=dict(counts), successes=counts.get('success', 0),
            rejections=counts.get('rejected', 0),
            method=('wall_seconds is Python perf_counter around the CLI build process (tool discovery, identity scanning '
                    'and link included), distinct from product 300s deadline; RSS is /bin/ps polled at requested 50ms '
                    'lower bound, tree sum repeats shared pages and plugin shares opt address space; short-lived tools may '
                    'be missed; OS page cache not cleared; 380s harness wait only reaps hangs'),
            uncovered=['full macOS 1B material/negative matrix', 'EH/TAPI variants', 'runtime RSS/throughput',
                       'exact instantaneous compiler RSS proof'],
            macos_execution_claim='only the runner executing this script supplies macOS arm64 evidence',
            release_authorized=False))
    save()

    def build_case(label, sample, passes, repeat, cwd, baseline=None):
        case_dir = receipt / label
        case_dir.mkdir(parents=True, exist_ok=False)
        origin = source_dir / (sample['name'] + '.xiao')
        src = cwd / (sample['name'] + '.xiao')
        if repeat:
            assert src.is_file() and sha_file(src) == sample['sha256']
        else:
            cwd.mkdir(parents=True, exist_ok=False)
            assert not (cwd / '.xiao-cache').exists(), 'fresh cache required'
            shutil.copyfile(origin, src)
        out = cwd / ('artifact' + ('.exe' if os.name == 'nt' else ''))
        aux_ir = out.with_suffix('.ll')
        out.write_bytes(OLD_SENTINEL)
        cache = cwd / '.xiao-cache' / 'xiao.obfuscation.v1'
        cache_before = cache_entries(cache)
        if repeat:
            assert cache_before, 'repeat requires populated cache'
        env_case = env.copy()
        env_case['XIAO_HOME'] = str(cwd / 'home')
        cmd = cli + ['build', str(src), '-o', str(out), '-O0', '--json']
        cmd += ['-fla', '-bcf', '-sub', '--obf-seed', '1'] if passes else ['--emit-llvm', str(cwd / 'plain.ll')]
        row = dict(case=label, source=sample['name'], source_sha256=sample['sha256'], passes=passes,
                   repeat=repeat, argv=cmd, status='running')
        rows.append(row)
        save()
        samples, errors, observed, seen = [], [], {}, {}
        tracked = set()
        stop = threading.Event()
        try:
            with (case_dir / 'cli.stdout.log').open('wb') as stdout, (case_dir / 'cli.stderr.log').open('wb') as stderr:
                start = time.perf_counter()
                proc = subprocess.Popen(cmd, cwd=cwd, env=env_case, stdout=stdout, stderr=stderr, start_new_session=True)
                def watch():
                    while not stop.is_set():
                        try:
                            processes = descendants(sample_ps(), proc.pid, tracked)
                            samples.append(dict(seconds=time.perf_counter() - start, processes=processes,
                                                tree_rss=sum(p['rss_bytes'] for p in processes)))
                            observe_staging(cwd, seen, observed)
                        except Exception as error:
                            errors.append(repr(error))
                        stop.wait(POLL_SECONDS)
                thread = threading.Thread(target=watch, daemon=True)
                thread.start()
                timed_out = False
                try:
                    row['exit'] = proc.wait(timeout=HARNESS_TIMEOUT)
                except subprocess.TimeoutExpired:
                    timed_out = True
                    os.killpg(proc.pid, signal.SIGKILL)
                    row['exit'] = proc.wait()
                finally:
                    row['wall_seconds'] = time.perf_counter() - start
                    stop.set()
                    thread.join(timeout=7)
            row['harness_timeout'] = timed_out
            row['orphans'] = find_orphans(proc.pid, tracked)
            peaks = {}
            for obs in samples:
                for process in obs['processes']:
                    key = (process['pid'], process['start_time'])
                    old = peaks.get(key, dict(process, peak_rss=0))
                    old['peak_rss'] = max(old['peak_rss'], process['rss_bytes'])
                    peaks[key] = old
            row.update(process_peaks=list(peaks.values()),
                       sampled_tree_peak_rss=max((obs['tree_rss'] for obs in samples), default=None),
                       sampling_errors=errors, sample_count=len(samples),
                       actual_max_interval_seconds=max((b['seconds'] - a['seconds']
                                                        for a, b in zip(samples, samples[1:])), default=None),
                       bun_processes=[value for value in peaks.values()
                                      if P(value['command']).name.lower().startswith('bun')],
                       rss_sampled_within_1GiB=all(value['peak_rss'] <= 1073741824 for value in peaks.values())
                       if peaks else None,
                       finished=True)
            with gzip.open(case_dir / 'rss-samples.jsonl.gz', 'wt', encoding='utf-8') as handle:
                for obs in samples:
                    handle.write(json.dumps(obs) + '\n')
            raw_stdout = (case_dir / 'cli.stdout.log').read_bytes()
            try:
                response = json.loads(raw_stdout)
            except ValueError:
                response = None
            row['response'] = response
            if timed_out or row['orphans']:
                row.update(status='failed', error='harness timeout or orphan processes')
                raise AssertionError((row['error'], row['harness_timeout'], row['orphans']))
            assert response is not None, 'CLI stdout is not JSON'
            error = response.get('error') or {}
            row.update(code=error.get('code'), stage=error.get('phase'),
                       old_exe_sha256=sha_bytes(OLD_SENTINEL), old_preserved=out.read_bytes() == OLD_SENTINEL)
            if row['exit'] != 0:
                row.update(no_new_ir=not aux_ir.exists(), no_success_cache=cache_entries(cache) == cache_before,
                           cache_entries_before=cache_before, cache_entries_after=cache_entries(cache),
                           snapshots=save_snapshots(case_dir, observed, False))
                validate_rejection(row)
                row['status'] = 'rejected'
                save()
                return row
            assert not row['old_preserved'] and response.get('exit_code') == 0, (row['old_preserved'], response)
            assert not aux_ir.exists(), 'successful obfuscation must not publish auxiliary IR'
            cache_after = cache_entries(cache)
            row.update(cache_hit=json.loads(response['value']['value'])['cache_hit'] if passes else None,
                       cache_entries_before=cache_before, cache_entries_after=cache_after,
                       no_success_cache=cache_after == cache_before,
                       artifact_sha256_after=sha_file(out), exe_bytes=out.stat().st_size,
                       exe_sha256=sha_file(out), no_new_ir=True)
            result = run_executable(out, case_dir, cwd, env_case)
            run_stdout = (case_dir / 'run.stdout.log').read_bytes()
            run_stderr = (case_dir / 'run.stderr.log').read_bytes()
            row.update(runtime_exit=result['exit'], runtime_wall_seconds=result['wall_seconds'],
                       runtime_harness_timeout=result['harness_timeout'], runtime_orphans=result['orphans'],
                       runtime_sample_count=result['sample_count'], runtime_sampling_errors=result['sampling_errors'],
                       stdout_hex=run_stdout.hex(), stderr_hex=run_stderr.hex())
            assert result['exit'] == 0 and not result['harness_timeout'] and not result['orphans'], result
            assert run_stdout == sample['stdout'] and run_stderr == b'', (label, run_stdout, run_stderr)
            if not passes:
                assert not repeat
                plain_ir = cwd / 'plain.ll'
                assert plain_ir.is_file()
                shutil.copyfile(plain_ir, case_dir / 'plain.ll')
                row['plain_ir'] = dict(bytes=plain_ir.stat().st_size, sha256=sha_file(plain_ir))
                row['semantic_equal'] = True
                row['snapshots'] = save_snapshots(case_dir, observed, False)
            else:
                identity = helper.embedded(out)
                identity_path = case_dir / 'identity.json'
                identity_path.write_text(json.dumps(identity, indent=2) + '\n', encoding='utf-8')
                counts = validate_identity(identity, core_sha, runtime_sha, manifest)
                row.update(identity_sha256=sha_file(identity_path), identity_config=identity['config'],
                           budget_policy=identity['budget_policy'], core_sha256=identity['core_sha256'],
                           target=identity['target'], counts=counts,
                           changed_functions={entry['pass']: len(entry['changed_functions'])
                                              for entry in identity['report']['passes']},
                           semantic_equal=True)
                if repeat:
                    assert row['cache_hit'] is True and cache_before == cache_after and cache_before
                    assert baseline is not None
                    assert identity == baseline['identity'] and row['exe_sha256'] == baseline['exe_sha256'], \
                        'repeat identity or EXE differs'
                    row['repeat_equal'] = True
                    row['snapshots'] = save_snapshots(case_dir, observed, False)
                else:
                    assert row['cache_hit'] is False and cache_before == [] and cache_after
                    for needed in ['input.ll', 'obfuscated.ll', 'embedded.ll']:
                        assert needed in observed, ('missing staging IR observation', label, needed)
                    final = canonical(observed['obfuscated.ll']) + main_block(observed['embedded.ll'])
                    assert sha_bytes(final) == identity['final_ir_sha256'], 'final IR identity mismatch'
                    assert sha_bytes(observed['input.ll']) == identity['source_ir_sha256'], 'input IR identity mismatch'
                    input_bytes, final_bytes = len(observed['input.ll']), len(final)
                    assert final_bytes <= MAX_IR_BYTES and final_bytes <= input_bytes * MAX_IR_GROWTH, \
                        (input_bytes, final_bytes)
                    row['ir'] = dict(input_bytes=input_bytes, final_bytes=final_bytes,
                                     growth=final_bytes / input_bytes, final_sha256=sha_bytes(final),
                                     matches_identity=True)
                    row['snapshots'] = save_snapshots(case_dir, observed, True)
                if row['wall_seconds'] > MAX_BUILD_WALL:
                    raise AssertionError('outer CLI wall exceeds 300s: ' + str(row['wall_seconds']))
                if not repeat and not (samples and row['bun_processes'] and row['rss_sampled_within_1GiB']):
                    raise AssertionError('RSS sampling missing Bun or single PID exceeded 1GiB')
            assert row['wall_seconds'] <= MAX_BUILD_WALL, row['wall_seconds']
            row['status'] = 'success'
            save()
            return row
        except BaseException as error:
            if row.get('status') == 'running':
                row['status'] = 'failed'
            if row.get('status') == 'failed':
                row.setdefault('error', repr(error))
            row.setdefault('finished', True)
            if 'snapshots' not in row:
                row['snapshots'] = save_snapshots(case_dir, observed, False)
            save()
            raise

    for sample in SAMPLES:
        name = sample['name']
        expected = EXPECTED_OUTCOMES[name]
        plain_cwd = work / (name + '-plain')
        plain = build_case(name + '-plain', sample, False, False, plain_cwd)
        assert plain['status'] == 'success' and plain['repeat'] is False, \
            ('plain build must succeed for fixed sample', name, plain['status'], plain.get('code'), plain.get('stage'))
        triple_cwd = work / (name + '-triple')
        first = build_case(name + '-triple', sample, True, False, triple_cwd)
        assert first['status'] == expected['status'], \
            ('sample outcome mismatch', name, expected['status'], first['status'], first.get('code'), first.get('stage'))
        if expected['status'] == 'rejected':
            assert first['code'] == expected['code'] and first['stage'] == expected['stage'], \
                ('sample rejection mismatch', name, expected['code'], expected['stage'], first['code'], first['stage'])
            assert expected['repeat'] is False and first['repeat'] is False
        else:
            assert expected['repeat'] is True
            identity = json.loads((receipt / (name + '-triple') / 'identity.json').read_text(encoding='utf-8'))
            repeat = build_case(name + '-triple-repeat', sample, True, True, triple_cwd,
                                baseline=dict(identity=identity, exe_sha256=first['exe_sha256']))
            assert repeat['status'] == 'success' and repeat['repeat'] is True, \
                ('repeat build must succeed for fixed success sample', name, repeat['status'])
    save(True)
    print('probe-macos-deep-cfg:', json.dumps([(r['case'], r['status'], r.get('code'), r.get('stage')) for r in rows]))


if __name__ == '__main__':
    main()
