"""Collect actual Bun CLI search-root results on Darwin arm64."""

import argparse
import os
import platform
import shutil
import stat
import subprocess
import sys
import time
from pathlib import Path

from roots_contract import (BATCH, CANDIDATES, CASES, DENIED, DOMAIN, FIXED, MANIFEST, PRELOAD,
                            PROFILES, REQUEST_ENV, RSS_INTERVAL, RUNTIME, SAMPLE, SCHEMA, SOURCE,
                            cli_argv, common_overrides, core_path, core_record, fixture_paths,
                            inventory_module, isolated_work, load, progress, request_id, require, require_unoptimized,
                            runner_root, runtime_record, sha, sha_bytes, write)

inventory_probe = inventory_module("probe-macos-r8.py", "r8_inventory_probe")


def tmp_identity(path, info):
    require(stat.S_ISDIR(info.st_mode) and not path.is_junction() and info.st_ino > 0,
            f"invalid CLI temporary directory: {path}")
    return info.st_dev, info.st_ino


def state(cli, output, allocated_tmp):
    # scandir propagates traversal failures, including those inside the cache.
    info = cli.lstat()
    require(stat.S_ISDIR(info.st_mode) and not cli.is_junction(), f"invalid CLI working directory: {cli}")
    device = info.st_dev
    tmp = cli / "tmp"
    tmp_seen = False
    cache = cli / ".xiao-cache"
    nodes, files, directories, residue = {}, {}, [], []
    binary = exe = None

    def visit(directory):
        nonlocal binary, exe, tmp_seen
        with os.scandir(directory) as entries:
            for entry in entries:
                path = Path(entry.path)
                info = path.lstat()
                require(info.st_dev == device, f"CLI snapshot spans devices: {path}")
                is_dir = stat.S_ISDIR(info.st_mode)
                if path == tmp:
                    require(tmp_identity(tmp, info) == allocated_tmp, f"CLI temporary directory identity changed: {tmp}")
                    tmp_seen = True
                if path.suffix in (".ll", ".bc") or path.name.startswith(".xiao-obf-"):
                    residue.append(path.relative_to(cli).as_posix())
                if path.is_relative_to(cache):
                    name = path.relative_to(cache).as_posix()
                    if is_dir:
                        if path != cache:
                            directories.append(name)
                    else:
                        require(path != cache and stat.S_ISREG(info.st_mode), f"invalid cache node: {path}")
                        files[name] = sha(path)
                    nodes[name] = inventory_probe.node_metadata(info, "directory" if is_dir else "file")
                elif path == output:
                    binary = inventory_probe.executable(path)
                    exe = inventory_probe.node_metadata(info, "file")
                if is_dir:
                    visit(path)

    visit(cli)
    require(tmp_seen, f"missing CLI temporary directory: {tmp}")
    require(tmp_identity(tmp, tmp.lstat()) == allocated_tmp, f"CLI temporary directory identity changed: {tmp}")
    payload = inventory_probe.identity(binary) if binary is not None else None
    return {"exe_sha256": sha_bytes(binary) if binary is not None else None,
            "identity_sha256": sha_bytes(payload) if payload is not None else None,
            "cache_dirs": sorted(directories), "cache_files": files, "residue": sorted(residue),
            "exe": exe, "cache_metadata": nodes}, payload


def inspect_roots(work, profile):
    parent = work / "roots"
    info = parent.lstat()
    require(stat.S_ISDIR(info.st_mode) and stat.S_IMODE(info.st_mode) == 0o700, "fixture parent mode")
    paths = fixture_paths(work, profile)
    for path in paths:
        require(stat.S_ISDIR(path.lstat().st_mode) and path.resolve(strict=True) == path
                and not any(path.iterdir()), f"expected a real empty fixture directory: {path}")
    return {"empty_roots": len(paths), "parent_mode": stat.S_IMODE(info.st_mode)}


def denied_access(path):
    def attempt(action):
        try:
            action(path)
        except OSError as error:
            return error.errno
        return None

    def enumerate_directory(directory):
        with os.scandir(directory) as children:
            next(children, None)

    denied = {"stat_errno": attempt(os.stat), "scandir_errno": attempt(enumerate_directory)}
    require(denied == DENIED, "sealed fixture must reject both stat and directory enumeration")
    return denied


def run_case(case, profile, row, prefix, argv, cli, env, work):
    row["guard"] = None
    if case != "roots-65":
        row.update(inventory_probe.cli_run(prefix, argv, cli, env))
        return

    parent = work / "roots"
    first = fixture_paths(work, profile)[0]
    original_mode = stat.S_IMODE(parent.lstat().st_mode)
    parent.chmod(0)
    try:
        guard = {"path": str(first), "sealed_mode": stat.S_IMODE(parent.lstat().st_mode),
                 "before_cli": denied_access(first)}
        row["guard"] = guard
        row.update(inventory_probe.cli_run(prefix, argv, cli, env))
        guard["after_cli"] = denied_access(first)
    finally:
        parent.chmod(original_mode)
    guard["restored_mode"] = stat.S_IMODE(parent.lstat().st_mode)


def probe(root):
    work, receipt = isolated_work(root), root / "receipt"
    source, cli = work / "source", work / "cli"
    runtime = work / "target/release/libxiao_runtime.a"
    sdk = Path(subprocess.check_output(["xcrun", "--show-sdk-path"], text=True, timeout=30).strip()).resolve(strict=True)
    fixed = load(receipt / FIXED)
    require(sha(source / MANIFEST) == sha(receipt / FIXED), "fixed manifest must be restored after compiling both cores")
    inventory_probe.check_materials(fixed)
    runtime_input = runtime_record(runtime)
    require(runtime_input == load(receipt / RUNTIME), "Runtime changed after build")
    manifests = {profile: (receipt / CANDIDATES[profile]).read_bytes() for profile in PROFILES}
    cores = {profile: core_record(core_path(work, profile), manifests[profile], manifests[other])
             for profile, other in (("64", "65"), ("65", "64"))}

    cli.mkdir()
    tmp = cli / "tmp"
    tmp.mkdir()
    allocated_tmp = tmp_identity(tmp, tmp.lstat())
    (receipt / "cases").mkdir()
    require(not any((path / "config.xiao").exists() for path in (cli, *cli.parents)), "ambient CLI config")
    sample = cli / "sub-iterator.xiao"
    shutil.copyfile(source / SAMPLE, sample)
    require(sha(sample) == load(receipt / SOURCE)["sample_sha256"], "sample bytes differ")
    output = cli / "sub-iterator"
    tools = {entry["role"]: entry for entry in fixed["files"]}
    bun = shutil.which("bun")
    require(bun is not None, "missing Bun")
    overrides = common_overrides(work, tools)
    env = {key: value for key, value in os.environ.items() if not key.startswith("XIAO_")}
    env.update(overrides, PATH=str(Path(tools["opt"]["path"]).parent) + os.pathsep + os.environ["PATH"], NO_COLOR="1")
    preload = work / PRELOAD
    shutil.copyfile(Path(__file__).with_name(PRELOAD), preload)
    argv = cli_argv(bun, work)
    records = []
    summary = {
        "schema_version": SCHEMA, "batch": BATCH, "complete": False,
        "system": platform.system(), "arch": platform.machine(), "work": str(work), "sdk": str(sdk),
        "argv": argv, "overrides": overrides, "cores": cores,
        "request_preload_sha256": sha(preload), "runtime": runtime_input,
        "fixed_manifest_sha256": sha(receipt / FIXED),
        "rss": {"source": "/bin/ps pid,ppid,rss", "sleep_seconds": RSS_INTERVAL, "lower_bound": True},
        "records": records,
    }
    summary_file = receipt / "summary.json"
    write(summary_file, summary)

    for case, profile in CASES.items():
        req = request_id(work, case)
        core = core_path(work, profile)
        case_env = env | {"XIAO_CORE_PATH": str(core), REQUEST_ENV: req}
        row = {"case": case, "profile": profile, "root_count": int(profile), "request_id": req,
               "core_path": str(core), "core_sha256": cores[profile]["sha256"]}
        records.append(row)
        prefix = receipt / "cases" / case
        try:
            started = time.monotonic()
            row["fixture_before"] = inspect_roots(work, profile)
            row["fixture_seconds"] = time.monotonic() - started
            row["before"], _ = state(cli, output, allocated_tmp)
            run_case(case, profile, row, prefix, argv, cli, case_env, work)
            row["after"], payload = state(cli, output, allocated_tmp)
            row["fixture_after"] = inspect_roots(work, profile)
            require(payload is not None, f"{case}: no executable after CLI exit {row['exit']}")
            if case == "roots-64":
                (receipt / "identity.json").write_bytes(payload)
                entry = cli / ".xiao-cache" / DOMAIN / sha_bytes(payload)
                shutil.copyfile(entry / "success.json", receipt / "success.json")
            with prefix.with_suffix(".run.stdout.log").open("wb") as stdout, prefix.with_suffix(".run.stderr.log").open("wb") as stderr:
                row["run_exit"] = subprocess.run([output], cwd=cli, env=case_env, stdout=stdout, stderr=stderr,
                                                 timeout=15).returncode
        finally:
            write(summary_file, summary)
        sys.stdout.buffer.write(progress(row))
        sys.stdout.buffer.flush()
        require(not row["timed_out"] and row["exit"] == (2 if case == "roots-65" else 0), f"{case}: unexpected exit")

    inventory_probe.check_materials(fixed)
    require(all(sha(core_path(work, profile)) == cores[profile]["sha256"] for profile in PROFILES)
            and sha(runtime) == runtime_input["sha256"] and sha(sample) == load(receipt / SOURCE)["sample_sha256"]
            and sha(source / MANIFEST) == summary["fixed_manifest_sha256"]
            and sha(preload) == summary["request_preload_sha256"], "probe inputs changed")
    summary["complete"] = True
    write(summary_file, summary)


def main():
    require_unoptimized()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True)
    args = parser.parse_args()
    if (platform.system(), platform.machine()) != ("Darwin", "arm64") or os.geteuid() == 0:
        parser.error("the actual CLI probe requires an unprivileged Darwin arm64 runner")
    probe(runner_root(args.root))


if __name__ == "__main__":
    main()
