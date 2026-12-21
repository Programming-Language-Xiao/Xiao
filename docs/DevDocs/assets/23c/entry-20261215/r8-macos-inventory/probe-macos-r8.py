"""Collect actual Bun CLI inventory results on Darwin arm64."""

import argparse
import os
import platform
import shutil
import signal
import stat
import subprocess
import time
from pathlib import Path

from r8_contract import (BATCH, CANDIDATE, CASES, CLI_FLAGS, CLI_TIMEOUT, DOMAIN, FILE_LIMIT,
                         FIXED, MANIFEST, MAX_BYTES, MAX_DEPTH, MAX_ENTRIES, PRELOAD, REQUEST_ENV,
                         RSS_INTERVAL, SAMPLE, SCHEMA, TOOL_OVERRIDES, core_record, executable,
                         load, request_id, require, require_unoptimized, sha, sha_bytes, write)

MAGIC = b"XIAO-OBF-V1\0"


def create_fixture(case, root):
    if case == "inventory-entries":
        for index in range(MAX_ENTRIES + 1):
            (root / f"e{index:05d}").touch(exist_ok=False)
    elif case == "inventory-depth":
        for level in range(1, MAX_DEPTH + 2):
            root /= f"d{level:02d}"
            root.mkdir()
    elif case == "inventory-bytes":
        with (root / "sparse-2gib.bin").open("xb") as handle:
            handle.truncate(MAX_BYTES + 1)


def inspect_fixture(root):
    files = directories = depth = logical = allocated = 0
    for directory, children, names in os.walk(root):
        directories += len(children)
        depth = max(depth, len(Path(directory).relative_to(root).parts))
        files += len(names)
        for name in names:
            stat = (Path(directory) / name).stat()
            logical += stat.st_size
            allocated += stat.st_blocks * 512
    return {"files": files, "directories": directories, "depth": depth,
            "logical_bytes": logical, "allocated_bytes": allocated}


def process_tree(root_pid):
    output = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,rss="], text=True, timeout=5)
    rows = [tuple(map(int, line.split())) for line in output.splitlines() if line.strip()]
    selected = {root_pid}
    while True:
        descendants = {pid for pid, parent, _ in rows if parent in selected}
        if descendants <= selected:
            return {pid: kib * 1024 for pid, _, kib in rows if pid in selected}
        selected.update(descendants)


def cli_run(prefix, argv, cwd, env):
    started = time.monotonic()
    samples = []
    tree = {}
    with prefix.with_suffix(".stdout.log").open("wb") as stdout, prefix.with_suffix(".stderr.log").open("wb") as stderr:
        with subprocess.Popen(argv, cwd=cwd, env=env, stdout=stdout, stderr=stderr, start_new_session=True) as proc:
            try:
                while proc.poll() is None and time.monotonic() - started < CLI_TIMEOUT:
                    tree = process_tree(proc.pid)
                    rss = sum(tree.values())
                    if rss > 0:
                        samples.append(rss)
                    time.sleep(RSS_INTERVAL)
            finally:
                timed_out = proc.poll() is None
                if timed_out:
                    # LLVM tools may have left Bun's process group.
                    for pid in tree.keys() - {proc.pid}:
                        try:
                            os.kill(pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                    try:
                        os.killpg(proc.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    proc.wait(timeout=15)
    write(prefix.with_suffix(".rss.json"), samples)
    return {"exit": proc.returncode, "timed_out": timed_out, "seconds": time.monotonic() - started,
            "rss_samples": len(samples), "rss_peak_bytes": max(samples, default=0)}


def identity(binary):
    require(binary.count(MAGIC) == 1, "expected one executable identity")
    start = binary.index(MAGIC) + len(MAGIC)
    length = int.from_bytes(binary[start:start + 8], "little")
    require(0 < length < FILE_LIMIT, "embedded identity length")
    end = start + 8 + length
    payload = binary[start + 8:end]
    require(binary[end:end + 64] == sha_bytes(payload).encode("ascii"), "embedded identity digest")
    return payload


def node_metadata(info, kind):
    metadata = {"type": kind, "inode": info.st_ino, "ctime_ns": info.st_ctime_ns, "mtime_ns": info.st_mtime_ns}
    if kind == "file":
        metadata["bytes"] = info.st_size
    return metadata


def state(cli, output):
    cache = cli / ".xiao-cache"
    cache_dirs, cache_files, cache_metadata = [], {}, {}
    if os.path.lexists(cache):
        info = cache.lstat()
        require(stat.S_ISDIR(info.st_mode), f"expected cache directory: {cache}")
        cache_metadata["."] = node_metadata(info, "directory")
        for path in sorted(cache.rglob("*")):
            name = path.relative_to(cache).as_posix()
            info = path.lstat()
            if stat.S_ISDIR(info.st_mode):
                cache_dirs.append(name)
                cache_metadata[name] = node_metadata(info, "directory")
            else:
                require(stat.S_ISREG(info.st_mode), f"expected regular cache file: {path}")
                cache_files[name] = sha(path)
                cache_metadata[name] = node_metadata(info, "file")
    names = [path.relative_to(cli).as_posix() for path in cli.rglob("*")
             if path.suffix in (".ll", ".bc") or path.name.startswith(".xiao-obf-")]
    binary, exe = None, None
    if os.path.lexists(output):
        info = output.lstat()
        binary = executable(output)
        exe = node_metadata(info, "file")
    payload = identity(binary) if binary is not None else None
    return {
        "exe_sha256": sha_bytes(binary) if binary is not None else None,
        "identity_sha256": sha_bytes(payload) if payload is not None else None,
        "cache_dirs": cache_dirs, "cache_files": cache_files, "residue": sorted(names),
        "exe": exe, "cache_metadata": cache_metadata,
    }, payload


def check_materials(manifest):
    for entry in manifest["files"]:
        require(sha(Path(entry["path"])) == entry["sha256"], f"fixed material changed: {entry['role']}")


def probe(root):
    work, receipt = root / "work", root / "receipt"
    source, cli, fixture = work / "source", work / "cli", work / "fixture"
    core = work / "target/debug/xiao-core"
    runtime = work / "target/release/libxiao_runtime.a"
    candidate_file = receipt / CANDIDATE
    candidate = load(candidate_file)
    manifest_bytes = candidate_file.read_bytes()
    require((source / MANIFEST).read_bytes() == manifest_bytes, "candidate manifest bytes differ")
    built_core = core_record(core, manifest_bytes)
    check_materials(candidate)
    sdk = Path(subprocess.check_output(["xcrun", "--show-sdk-path"], text=True, timeout=30).strip()).resolve(strict=True)

    cli.mkdir()
    (cli / "tmp").mkdir()
    (receipt / "cases").mkdir()
    require(not any((path / "config.xiao").exists() for path in (cli, *cli.parents)), "ambient CLI config")
    sample = cli / "sub-iterator.xiao"
    shutil.copyfile(source / SAMPLE, sample)
    require(sha(sample) == load(receipt / "setup/source.json")["sample_sha256"], "sample bytes differ")
    output = cli / "sub-iterator"
    tools = {entry["role"]: entry["path"] for entry in candidate["files"]}
    bun = shutil.which("bun")
    require(bun is not None, "missing Bun")
    overrides = {key: tools[role] for role, key in TOOL_OVERRIDES.items()}
    overrides.update(XIAO_CORE_PATH=str(core), XIAO_RUNTIME_LIBRARY=str(runtime),
                     XIAO_STDLIB_ROOT=str(source / "stdlib"), XIAO_HOME=str(cli / "home"),
                     XIAO_GLOBAL_CONFIG=str(cli / "home/config.xiao"), TMPDIR=str(cli / "tmp"))
    env = {key: value for key, value in os.environ.items() if not key.startswith("XIAO_")}
    env.update(overrides, PATH=str(Path(tools["opt"]).parent) + os.pathsep + os.environ["PATH"], NO_COLOR="1")
    preload = source / PRELOAD
    shutil.copyfile(Path(__file__).with_name("request-id.ts"), preload)
    argv = [bun, "--preload", str(preload), str(source / "cli/ts/src/main.ts"),
            "build", str(sample), "-o", str(output), *CLI_FLAGS]
    records = []
    summary = {
        "schema_version": SCHEMA, "batch": BATCH, "complete": False, "system": platform.system(), "arch": platform.machine(),
        "work": str(work), "sdk": str(sdk), "argv": argv, "overrides": overrides,
        "core": built_core, "request_preload_sha256": sha(preload),
        "runtime_sha256": sha(runtime), "fixed_manifest_sha256": sha(receipt / FIXED),
        "rss": {"source": "/bin/ps pid,ppid,rss", "sleep_seconds": RSS_INTERVAL, "lower_bound": True},
        "records": records,
    }
    summary_file = receipt / "summary.json"
    write(summary_file, summary)

    for case in CASES:
        require(not any(fixture.iterdir()), "fixture must start empty")
        req = request_id(work, case)
        row = {"case": case, "request_id": req}
        records.append(row)
        prefix = receipt / "cases" / case
        try:
            started = time.monotonic()
            create_fixture(case, fixture)
            row["fixture"] = inspect_fixture(fixture)
            row["fixture_seconds"] = time.monotonic() - started
            if case == "inventory-bytes":
                require(row["fixture"]["allocated_bytes"] < FILE_LIMIT, "expected sparse allocation")
            row["before"], _ = state(cli, output)
            row.update(cli_run(prefix, argv, cli, env | {REQUEST_ENV: req}))
            row["after"], payload = state(cli, output)
            require(payload is not None, f"{case}: no executable after CLI exit {row['exit']}")
            if case == "baseline-miss":
                (receipt / "identity.json").write_bytes(payload)
                entry = cli / ".xiao-cache" / DOMAIN / sha_bytes(payload)
                shutil.copyfile(entry / "success.json", receipt / "success.json")
            with prefix.with_suffix(".run.stdout.log").open("wb") as stdout, prefix.with_suffix(".run.stderr.log").open("wb") as stderr:
                row["run_exit"] = subprocess.run([output], cwd=cli, env=env, stdout=stdout, stderr=stderr, timeout=15).returncode
        finally:
            shutil.rmtree(fixture)
            fixture.mkdir()
            row["fixture_empty_after"] = not any(fixture.iterdir())
            write(summary_file, summary)
        print(case, row["exit"], row["seconds"], row["rss_peak_bytes"], req, flush=True)
        require(not row["timed_out"], f"{case}: CLI timeout")

    check_materials(candidate)
    require(sha(core) == built_core["sha256"] and sha(runtime) == summary["runtime_sha256"], "build inputs changed")
    summary["complete"] = True
    write(summary_file, summary)


def main():
    require_unoptimized()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True)
    args = parser.parse_args()
    if (platform.system(), platform.machine()) != ("Darwin", "arm64"):
        parser.error("the actual CLI probe requires Darwin arm64")
    probe(args.root.resolve(strict=True))


if __name__ == "__main__":
    main()
