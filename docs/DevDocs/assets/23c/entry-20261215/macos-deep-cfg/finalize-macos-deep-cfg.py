"""Collect bounded macOS deep CFG receipt evidence and reject secrets or oversize files."""
import argparse, datetime, hashlib, json, os, pathlib, shutil, subprocess, sys
P = pathlib.Path
MAX_BYTES = 1024 * 1024
PRIVATE_MARKERS = [b'PRIVATE KEY-----']


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha_file(path):
    return sha_bytes(P(path).read_bytes())


def write_json(path, value):
    P(path).write_text(json.dumps(value, indent=2) + '\n', encoding='utf-8')


def find_repo():
    here = P(__file__).resolve().parent
    for candidate in [here, *here.parents]:
        if (candidate / 'core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json').is_file():
            return candidate
    raise SystemExit('cannot locate repository root')


def version(argv):
    try:
        result = subprocess.run(argv, capture_output=True, text=True, timeout=20)
        return (result.stdout or result.stderr).strip() or None
    except (OSError, subprocess.SubprocessError):
        return None


def key_like(path, data):
    return any(token in path.name for token in ['server-key', 'untrusted-key']) \
        or path.suffix == '.pk8' or any(marker in data for marker in PRIVATE_MARKERS)


def identity(path):
    if not path or not P(path).is_file():
        return None
    path = P(path).resolve()
    return dict(path=str(path), bytes=path.stat().st_size, sha256=sha_file(path))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', required=True)
    parser.add_argument('--repo')
    parser.add_argument('--prepare-receipt')
    parser.add_argument('--core')
    parser.add_argument('--runtime')
    parser.add_argument('--probe-outcome')
    parser.add_argument('--verify-outcome')
    parser.add_argument('--prepare-outcome')
    parser.add_argument('--build-outcome')
    parser.add_argument('--artifact-name')
    args = parser.parse_args()
    receipt = P(args.receipt).resolve()
    repo = P(args.repo).resolve() if args.repo else find_repo()
    receipt.mkdir(parents=True, exist_ok=True)
    setup = receipt / 'setup'
    setup.mkdir(parents=True, exist_ok=True)
    quarantine = receipt.parent / (receipt.name + '-quarantine')
    omitted, problems = [], []

    def exclude(rel, reason, path):
        omitted.append(dict(path=rel, reason=reason,
                            bytes=path.stat().st_size if path.exists() else None,
                            sha256=sha_file(path) if path.is_file() else None))

    def copy_bounded(src, dst, name):
        rel = dst.relative_to(receipt).as_posix()
        if not src.is_file():
            return
        if src.stat().st_size >= MAX_BYTES:
            exclude(rel, 'source-exceeds-1MiB', src)
            return
        data = src.read_bytes()
        if key_like(src, data):
            exclude(rel, 'private-key-material', src)
            problems.append('private key material in setup source: ' + str(src))
            return
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, dst)

    if args.prepare_receipt and P(args.prepare_receipt).is_dir():
        prepare = P(args.prepare_receipt).resolve()
        for src in sorted(path for path in prepare.rglob('*') if path.is_file()):
            copy_bounded(src, setup / src.relative_to(prepare), src)
    for path in sorted(p for p in receipt.rglob('*') if p.is_file()):
        rel = path.relative_to(receipt).as_posix()
        size = path.stat().st_size
        if size >= MAX_BYTES:
            data = b''
            reason = 'exceeds-1MiB'
        else:
            data = path.read_bytes()
            reason = 'private-key-material' if key_like(path, data) else None
        if reason:
            target = quarantine / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
            path.unlink()
            omitted.append(dict(path=rel, reason=reason, bytes=size,
                                sha256=sha_bytes(data) if data else None))
            if reason == 'private-key-material' or not rel.startswith('setup/'):
                problems.append(rel + ': ' + reason)
    manifest_path = setup / 'compiled-macos-manifest.json'
    summary_meta = None
    summary_path = receipt / 'macos-deep-cfg.json'
    if summary_path.is_file():
        try:
            summary = json.loads(summary_path.read_text(encoding='utf-8'))
            summary_meta = dict(
                complete=summary.get('complete'), policy=summary.get('policy'),
                outcomes=summary.get('outcomes'), successes=summary.get('successes'),
                rejections=summary.get('rejections'), samples=len(summary.get('samples', [])),
                records=len(summary.get('records', [])), host=summary.get('host'),
                release_authorized=summary.get('release_authorized'))
        except (OSError, json.JSONDecodeError) as error:
            summary_meta = dict(error=repr(error))
    template_head_sha = None
    try:
        shown = subprocess.run(['git', '-C', str(repo), 'show',
                                'HEAD:core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json'],
                               capture_output=True, timeout=30)
        if shown.returncode == 0:
            template_head_sha = sha_bytes(shown.stdout)
    except (OSError, subprocess.SubprocessError):
        pass
    default_artifact = ('ollvm-macos-deep-cfg-' + str(os.environ.get('GITHUB_RUN_ID')) + '-'
                        + str(os.environ.get('GITHUB_RUN_ATTEMPT'))) if os.environ.get('GITHUB_RUN_ID') else None
    ci = dict(
        schema_version=1, created_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),
        workflow=os.environ.get('GITHUB_WORKFLOW'), repository=os.environ.get('GITHUB_REPOSITORY'),
        run_id=os.environ.get('GITHUB_RUN_ID'), run_attempt=os.environ.get('GITHUB_RUN_ATTEMPT'),
        job=os.environ.get('GITHUB_JOB'), sha=os.environ.get('GITHUB_SHA'), ref=os.environ.get('GITHUB_REF'),
        event=os.environ.get('GITHUB_EVENT_NAME'),
        runner=dict(os=os.environ.get('RUNNER_OS'), arch=os.environ.get('RUNNER_ARCH'),
                    image_os=os.environ.get('ImageOS'), image_version=os.environ.get('ImageVersion')),
        outcomes=dict(prepare=args.prepare_outcome, build=args.build_outcome,
                      probe=args.probe_outcome, verify=args.verify_outcome),
        tools=dict(rustc=version(['rustc', '--version']), cargo=version(['cargo', '--version']),
                   bun=version(['bun', '--version']), python=version(['python3', '--version']),
                   uname=version(['uname', '-a']), sw_vers=version(['sw_vers'])),
        materials=dict(
            core=identity(args.core), runtime=identity(args.runtime),
            compiled_manifest=identity(manifest_path),
            committed_template_head_sha256=template_head_sha),
        probe=summary_meta,
        artifact=dict(name=args.artifact_name or default_artifact, max_single_file_bytes=MAX_BYTES,
                      private_key_files='forbidden'),
        omitted=omitted, problems=problems, release_authorized=False)
    write_json(receipt / 'ci.json', ci)
    if omitted:
        write_json(receipt / 'omitted.json', dict(omitted=omitted))
    files = []
    for path in sorted(p for p in receipt.rglob('*') if p.is_file() and p.relative_to(receipt).as_posix() != 'index.json'):
        files.append(dict(path=path.relative_to(receipt).as_posix(), bytes=path.stat().st_size,
                          sha256=sha_file(path)))
    write_json(receipt / 'index.json', dict(schema_version=1, files=files))
    print('finalize-macos-deep-cfg:', len(files), 'files; omitted', len(omitted), 'problems', len(problems))
    if problems:
        for item in problems:
            print('PROBLEM:', item, file=sys.stderr)
        raise SystemExit(1)


if __name__ == '__main__':
    main()
