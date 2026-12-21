"""Extract the pinned LF snapshot and build the two macOS arm64 candidates."""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

from roots_contract import (CANDIDATE_LOG, CANDIDATES, CORE_BUILD_PREFIX, CORE_LOGS, FIXED,
                            HEAD, MANIFEST, ORDER, PROFILES, RUNTIME, RUNTIME_PREFIX, SAMPLE, SOURCE, archive,
                            candidate, check_manifest, core_path, core_record, fixture_paths,
                            git_blob, guard_source, isolated_work, load, parse_json, require, require_unoptimized,
                            runner_root, runtime_record, sha, source_record, write)


def snapshot(repo, work, receipt):
    if subprocess.run(["git", "cat-file", "-e", f"{HEAD}^{{commit}}"], cwd=repo,
                      stderr=subprocess.DEVNULL, timeout=30).returncode:
        subprocess.run(["git", "fetch", "--no-tags", "--depth=1", "origin", HEAD],
                       cwd=repo, check=True, timeout=180)

    tar_path = work / "source.tar"
    source = work / "source"
    source.mkdir()
    with tar_path.open("wb") as handle:
        archive(repo, handle)
    with tarfile.open(tar_path) as tar:
        tar.extractall(source, filter="data")

    template, sample = (git_blob(repo, name) for name in (MANIFEST, SAMPLE))
    require((source / MANIFEST).read_bytes() == template and (source / SAMPLE).read_bytes() == sample,
            "snapshot manifest or sample bytes differ")
    write(receipt / SOURCE, source_record(repo, sha(tar_path)))
    write(receipt / ORDER, guard_source(repo))


def prepare_candidates(repo, work, receipt):
    fixed_file = receipt / FIXED
    require((work / "source" / MANIFEST).read_bytes() == fixed_file.read_bytes(),
            "snapshot must contain the tool recipe's compiled manifest")
    template = parse_json(git_blob(repo, MANIFEST))
    fixed = load(fixed_file)
    sdk = Path(subprocess.check_output(["xcrun", "--show-sdk-path"], text=True, timeout=30).strip()).resolve(strict=True)
    (work / "roots").mkdir(mode=0o700)
    for path in fixture_paths(work, "65"):
        path.mkdir()
    for profile in PROFILES:
        proposed = candidate(fixed, work, profile)
        check_manifest(template, fixed, proposed, work, profile, sdk)
        write(receipt / CANDIDATES[profile], proposed)
        print(f"roots-{profile} {sha(receipt / CANDIDATES[profile])}", flush=True)


def build(_repo, work, receipt):
    source = work / "source"
    target = work / "target"
    manifest = source / MANIFEST
    env = os.environ | {"CARGO_TARGET_DIR": str(target)}
    cargo = ["cargo", "build", "--locked", "--manifest-path", "core/rust/Cargo.toml"]
    build_core = [*cargo, "--config", "profile.dev.package.sha2.opt-level=3",
                  "-p", "xiao-driver", "--bin", "xiao-core", "-j", "2"]

    def logged(name, action):
        path = receipt / name
        try:
            with path.open("wb") as log:
                action(log)
        except (OSError, ValueError, subprocess.SubprocessError):
            if path.is_file():
                with path.open("rb") as log:
                    log.seek(max(0, path.stat().st_size - 16 * 1024))
                    sys.stderr.buffer.write(log.read())
            raise

    def run(argv, log):
        subprocess.run(argv, cwd=source, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)

    # Candidate creation is logged by the workflow before this phase.
    require((receipt / CANDIDATE_LOG).is_file(), "missing candidate preparation log")
    fixed = (receipt / FIXED).read_bytes()
    require(manifest.read_bytes() == fixed, "unexpected manifest before the candidate builds")
    logged("setup/bun-install.log", lambda log: run(["bun", "install", "--frozen-lockfile"], log))
    rustc = subprocess.check_output(["rustc", "-vV"], cwd=source, text=True, timeout=30)
    binary = target / "debug/xiao-core"
    manifests = {profile: (receipt / CANDIDATES[profile]).read_bytes() for profile in PROFILES}
    try:
        for profile in PROFILES:
            payload = manifests[profile]
            other = manifests["65" if profile == "64" else "64"]
            # Force the include_str! dependency to be newer than the previous Cargo invocation.
            previous_mtime = manifest.stat().st_mtime_ns
            manifest.write_bytes(payload)
            require(manifest.stat().st_mtime_ns > previous_mtime, "candidate manifest mtime did not advance")
            destination = core_path(work, profile)

            def compile_core(log):
                run(build_core, log)
                require(manifest.read_bytes() == payload and os.access(binary, os.X_OK),
                        "build did not leave the expected candidate and executable")
                destination.parent.mkdir(parents=True)
                shutil.copy2(binary, destination)
                record = {"source_commit": HEAD, "profile": profile, "path": str(destination),
                          "core": core_record(destination, payload, other), "rustc_verbose": rustc}
                log.write((CORE_BUILD_PREFIX + json.dumps(record) + "\n").encode("utf-8"))

            logged(CORE_LOGS[profile], compile_core)
    finally:
        manifest.write_bytes(fixed)

    def compile_runtime(log):
        run([*cargo, "--release", "-p", "xiao-runtime", "--lib", "-j", "2"], log)
        runtime = runtime_record(target / "release/libxiao_runtime.a")
        write(receipt / RUNTIME, runtime)
        log.write((RUNTIME_PREFIX + json.dumps(runtime) + "\n").encode())

    logged("setup/runtime-build.log", compile_runtime)


def main():
    require_unoptimized()
    parser = argparse.ArgumentParser(description=__doc__)
    phases = {"snapshot": snapshot, "candidates": prepare_candidates, "build": build}
    parser.add_argument("phase", choices=phases)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--root", type=Path, required=True)
    args = parser.parse_args()
    repo = args.repo.resolve(strict=True)
    root = runner_root(args.root)
    require(not root.is_relative_to(repo) and not repo.is_relative_to(root), "use a runner temp directory")
    phases[args.phase](repo, isolated_work(root), root / "receipt")


if __name__ == "__main__":
    main()
