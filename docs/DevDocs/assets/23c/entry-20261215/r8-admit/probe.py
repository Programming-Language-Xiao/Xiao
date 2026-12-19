"""Collect actual WSL Bun CLI evidence for the R8 quota boundaries."""

import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import runpy
import shutil
import signal
import subprocess
import sys
import tarfile
import tempfile
import time

HEAD = "c5f339ee352b0786019746f634f5d513a3866022"
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
OLD = HERE.parent / "r8-inventory"
MANIFEST = "core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json"
SOURCE = "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
CLI = "cli/ts/src/main.ts"
ARCHIVE_PATHS = [".cargo/config.toml", "core/rust", "stdlib"]
INPUT_PATHS = [*ARCHIVE_PATHS, "cli/ts", "package.json", "bun.lock", SOURCE]
RUNTIME = Path("/root/23c2b-fixture-linux/libxiao_runtime.a")
RUSTC = "/root/.cargo/bin/rustc"
BUN = "/root/23b2-tools/bun-linux-x64/bun"
TARGET = Path("/root/23c6-build/target")
DOMAIN = "xiao.obfuscation.v1"
BYTES = 2**31
LOOKUPS = 65_536
CAP = 2**20
HIT = "xiao_r8_admit_hit"
PAD = "xiao_r8_admit_pad"
MISS = "xiao_r8_admit_missing"
ARCHIVE = b"!<arch>\n"
LEGACY = runpy.run_path(str(OLD / "probe.py"))
sha = LEGACY["sha"]
cache_snapshot = LEGACY["cache_snapshot"]


def git(*args):
    return subprocess.check_output(["git", "-C", REPO, *args], timeout=180)


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8", newline="\n")


def git_archive():
    return git("-c", "core.autocrlf=false", "-c", "core.eol=lf", "archive",
               "--format=tar", HEAD, "--", *ARCHIVE_PATHS)


def check_checkout_head(commit):
    """Check the recorded commit's production inputs against the source snapshot."""
    if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise ValueError("checkout_head must be a full commit ID")
    try:
        resolved = git("rev-parse", "--verify", f"{commit}^{{commit}}").decode().strip()
        if resolved != commit:
            raise ValueError("checkout_head must name a commit")
        git("diff", "--quiet", "--no-ext-diff", HEAD, commit, "--", *INPUT_PATHS)
    except subprocess.CalledProcessError as error:
        raise ValueError(f"checkout_head {commit}: unavailable or differs in production inputs") from error


def checked_checkout(checkout_git):
    commit = git("rev-parse", "HEAD").decode().strip()
    check_checkout_head(commit)
    checkout_root = REPO
    if checkout_git:
        checkout_root = subprocess.check_output(["wslpath", "-w", REPO], text=True).strip()
    subprocess.run(
        [checkout_git or "git", "-C", checkout_root, "-c", "core.safecrlf=false",
         "diff", "--quiet", "--no-ext-diff", commit, "--", *INPUT_PATHS, OLD.relative_to(REPO)],
        check=True, timeout=180,
    )
    # The previous receipt is an input to this probe and is pinned independently.
    git("diff", "--quiet", "--no-ext-diff", HEAD, commit, "--", OLD.relative_to(REPO))
    return commit


def inventory(root):
    """Count source-level charges including non-emitted directory/alias entries."""
    if root.resolve(strict=True) != root or not root.is_dir():
        raise ValueError(f"fixed root is not a canonical directory: {root}")

    def onerror(error):
        raise error

    files, directories, skipped = [], [], []
    for parent, subdirs, names in os.walk(root, followlinks=False, onerror=onerror):
        for name in [*subdirs, *names]:
            path = Path(parent) / name
            relative = str(path.relative_to(root))
            if path.is_symlink() and not path.is_file():
                skipped.append(relative)
            elif path.is_dir():
                directories.append(relative)
            else:
                if not path.is_file():
                    raise ValueError(f"invalid fixed-root entry: {path}")
                files.append([relative, str(path.resolve(strict=True)), path.stat().st_size])
    return {"root": str(root), "directories": sorted(directories),
            "skipped_aliases": sorted(skipped), "files": sorted(files)}


def embedded(exe):
    raw = exe.read_bytes()
    marker = b"XIAO-OBF-V1\0"
    assert raw.count(marker) == 1, "ambiguous executable identity marker"
    at = raw.index(marker) + len(marker)
    count = int.from_bytes(raw[at:at+8], "little")
    payload = raw[at+8:at+8+count]
    assert raw[at+8+count:at+8+count+64] == sha_bytes(payload).encode()
    return payload


def temps(work):
    return sorted(str(p.relative_to(work)) for p in work.rglob("*")
                  if p.suffix in (".ll", ".bc") or p.name.startswith(".xiao-obf-"))


def sample_tree(pid, wrapped, core):
    """Sample CLI tree and selected core separately; omit the strace wrapper."""
    parents = {}
    for stat in Path("/proc").glob("[0-9]*/stat"):
        try:
            tail = stat.read_bytes().rsplit(b")", 1)[1].split()
            parents[int(stat.parent.name)] = int(tail[1])
        except (OSError, IndexError, ValueError):
            continue
    descendants = {pid}
    while True:
        added = {i for i, parent in parents.items() if parent in descendants} - descendants
        if not added:
            break
        descendants.update(added)
    if wrapped:
        descendants.discard(pid)
    rss = core_rss = 0
    for child in descendants:
        proc = Path("/proc") / str(child)
        try:
            for line in (proc / "status").read_bytes().splitlines():
                if line.startswith(b"VmRSS:"):
                    value = int(line.split()[1])
                    rss += value
                    if (proc / "exe").readlink() == core:
                        core_rss = max(core_rss, value)
                    break
        except (OSError, IndexError, ValueError):
            continue
    return rss, core_rss


def run_cli(command, cwd, env, core, stdout, stderr, traced):
    start = time.monotonic()
    peaks = [0, 0]
    samples = 0
    with stdout.open("wb") as out, stderr.open("wb") as err:
        with subprocess.Popen(command, cwd=cwd, env=env, stdout=out, stderr=err,
                              start_new_session=True) as process:
            try:
                while process.poll() is None:
                    rss, core_rss = sample_tree(process.pid, traced, core)
                    peaks = [max(peaks[0], rss), max(peaks[1], core_rss)]
                    samples += bool(rss)
                    if time.monotonic() - start > 360:
                        raise TimeoutError("Bun CLI exceeded 360 s")
                    time.sleep(0.025)
            finally:
                if process.poll() is None:
                    os.killpg(process.pid, signal.SIGKILL)
                    process.wait()
    return process.returncode, round(time.monotonic() - start, 3), peaks, samples


def merge_unfinished(lines):
    """Recombine strace -f split <unfinished ...>/<... resumed> syscall lines."""
    marker = b" <unfinished ...>"
    pending = {}
    merged = []
    for line in lines:
        newline = b"\n" if line.endswith(b"\n") else b""
        body = line[:-1] if newline else line
        entry = re.match(rb"^(\d+)\s+(\S+)\s+(.*?)" + re.escape(marker) + rb"$", body)
        resume = re.match(rb"^(\d+)\s+\S+\s+<\.\.\.\s+(\w+)\s+resumed>(.*)$", body)
        if entry:
            pid, timestamp, prefix = entry.groups()
            pending[pid] = (timestamp, prefix)
            continue
        if resume:
            pid, _, rest = resume.groups()
            if pid not in pending:
                merged.append(line)
                continue
            timestamp, prefix = pending.pop(pid)
            if rest and not rest.startswith((b",", b")", b" ")):
                prefix += b" "
            combined = prefix + rest
            if combined.endswith(marker):
                pending[pid] = (timestamp, combined[: -len(marker)])
                continue
            merged.append(pid + b"   " + timestamp + b" " + combined + newline)
            continue
        merged.append(line)
    for pid, (timestamp, prefix) in pending.items():
        merged.append(pid + b"   " + timestamp + b" " + prefix + marker + b"\n")
    return merged


def traced_files(prefix, core, mode, receipt, case):
    """Preserve the merged path-filtered trace (all threads), or lookup witnesses."""
    assert prefix.is_file(), prefix
    lines = merge_unfinished(prefix.read_bytes().splitlines(keepends=True))
    exec_line = re.compile(rb'execve\("' + re.escape(os.fsencode(core)) + rb'",.* = 0')
    witnesses = [line for line in lines if exec_line.search(line)]
    assert len(witnesses) == 1, f"{case}: candidate core exec witness: {len(witnesses)}"
    pid_match = re.match(rb"^(\d+)\s+", witnesses[0])
    assert pid_match, witnesses[0]
    core_pid = int(pid_match.group(1))
    if mode == "lookup":
        names = re.compile(rb'"[^"]+/libxiao_r8_admit_(?:hit|pad|missing)\.(?:so|a)"')
        lines = [line for line in lines if exec_line.search(line) or names.search(line)]
    normalized = []
    for line in lines:
        match = re.match(rb"^\d+\s+", line)
        normalized.append(line[match.end():] if match else line)
    paths = []
    for index in range(0, len(normalized), 20_000):
        name = f"{case}.trace-{index // 20_000:02}.log.gz"
        (receipt / name).write_bytes(
            gzip.compress(b"".join(normalized[index:index+20_000]), mtime=0)
        )
        paths.append(name)
    return {"core_pid": core_pid, "files": paths, "mode": mode,
            "retained_lines": len(normalized)}


def make_candidate(profile, snapshot, manifest, directories, root, receipt, env):
    candidate = dict(manifest, link_directories=list(map(str, directories)))
    manifest_copy = receipt / f"linux-{profile}.json"
    write_json(manifest_copy, candidate)
    shutil.copyfile(manifest_copy, snapshot / MANIFEST)
    core = root / f"core-{profile}"
    argv = ["cargo", "build", "--locked", "--offline", "--manifest-path",
            str(snapshot / "core/rust/Cargo.toml"), "-p", "xiao-driver",
            "--bin", "xiao-core", "-j", "2"]
    print(f"building candidate {profile}", flush=True)
    start = time.monotonic()
    result = subprocess.run(argv, cwd=snapshot, env=env, capture_output=True, timeout=1200)
    elapsed = round(time.monotonic() - start, 3)
    log = receipt / f"cargo-{profile}.log"
    info = {"argv": argv, "cwd": str(snapshot), "exit": result.returncode,
            "elapsed_seconds": elapsed, "core_path": str(core),
            "manifest": manifest_copy.name, "manifest_sha256": sha(manifest_copy), "log": log.name}
    log.write_bytes(result.stdout + result.stderr)
    assert result.returncode == 0, log
    shutil.copyfile(TARGET / "debug/xiao-core", core)
    core.chmod(0o755)
    info["core_sha256"] = sha(core)
    with log.open("ab") as out:
        out.write((json.dumps(info, sort_keys=True) + "\n").encode())
    print(f"candidate {profile} built in {elapsed:.3f}s", flush=True)
    return info


def material_digests(manifest):
    actual = {item["path"]: sha(item["path"]) for item in manifest["files"]}
    assert actual == {item["path"]: item["sha256"] for item in manifest["files"]}
    return actual


def lookup_base(directories, fixed, scripts):
    """Count lookups outside the synthetic references, from the fixed link plan."""
    fixed_names = {record["root"]: {item[0] for item in record["files"]} for record in fixed}

    def probes(name):
        for i, root in enumerate(directories):
            for j, ext in enumerate(("so", "a"), 1):
                file = f"lib{name}.{ext}"
                if file in fixed_names.get(str(root), set()) or (i == 0 and file == "libc.so"):
                    return 2*i + j
        raise AssertionError(name)

    assert re.search(r"GROUP\s*\(\s*libgcc_s.so.1\s+-lgcc\s*\)", scripts["gcc_s"])
    for name in ("m", "c"):
        tokens = re.findall(r"[^\s()]+", scripts[name].split("GROUP", 1)[1])
        assert all(token == "AS_NEEDED" or token.startswith("/") for token in tokens)
    counts = {"runtime_ancestors": len(RUNTIME.parents), "gcc_s": probes("gcc_s"),
              "gcc_s_filename": len(directories), "gcc_s_lgcc": probes("gcc"),
              **{name: probes(name) for name in ("util", "rt", "pthread", "m", "dl", "c")}}
    return counts


def cases(summary, receipt, root, snapshot, cli_env, build_env, manifest, trace_cmd):
    work = root / "cli"
    work.mkdir()
    assert not any((p / "config.xiao").exists() for p in (work, *work.parents))
    source_bytes = git("show", f"{HEAD}:{SOURCE}")
    (work / "sub-iterator.xiao").write_bytes(source_bytes)
    assert sha_bytes(source_bytes) == summary["source_sha256"]
    output = work / "sub-iterator"
    argv = [BUN, str(REPO / CLI), "build", "sub-iterator.xiao", "-o", "sub-iterator",
            "-O0", "-sub", "--obf-seed", "1", "--json"]
    cli_env["XIAO_HOME"] = str(work / "home")
    summary["cli_env"] = {key: val for key, val in cli_env.items()
                          if key.startswith("XIAO_") or key == "NO_COLOR"}
    fixtures = [root / f"fixture-{i:02}" for i in range(63)]
    for directory in fixtures:
        directory.mkdir()
    fixed_roots = list(map(Path, manifest["link_directories"]))
    directories = [fixtures[0], *fixed_roots, *fixtures[1:62]]
    fixed = [inventory(path) for path in fixed_roots]
    scripts = {name: (directory / f"lib{name}.so").read_text(encoding="utf-8")
               for name, directory in [("gcc_s", fixed_roots[1]), ("m", fixed_roots[0]),
                                       ("c", fixed_roots[0])]}
    write_json(receipt / "fixed-inventory.json", {"roots": fixed, "scripts": scripts})
    nodes = sum(len(r["files"]) + len(r["directories"]) + len(r["skipped_aliases"]) for r in fixed)
    size = sum(item[2] for r in fixed for item in r["files"])
    baseline_count = lookup_base(directories, fixed, scripts)
    summary["fixed_inventory"] = {"nodes": nodes, "bytes": size,
                                  "files": [len(r["files"]) for r in fixed]}
    summary["lookup_base"] = baseline_count
    builds = summary["candidates"]
    builds["64"] = make_candidate("64", snapshot, manifest, directories, root, receipt, build_env)

    def run(case, fixture, *, profile="64", trace=None, paths=()):
        result = {"case": case, "candidate": profile, "fixture": fixture, "argv": argv,
                  "cwd": str(work), "fla": "not_run"}
        before = sha(output) if output.is_file() else None
        result["before"] = {"exe_sha256": before, "cache": cache_snapshot(work), "temps": temps(work),
                            "identity_sha256": sha_bytes(embedded(output)) if before else None}
        core = Path(builds[profile]["core_path"])
        result["core_path"] = str(core)
        env = dict(cli_env, XIAO_CORE_PATH=result["core_path"])
        stdout, stderr = (receipt / f"{case}.{stream}.log" for stream in ("stdout", "stderr"))
        prefix = root / f"raw-{case}"
        command = argv
        if trace:
            syscalls = "execve,statx,newfstatat"
            if trace != "lookup":
                syscalls += ",read,openat,close,readlink,readlinkat,getdents64"
            filters = [arg for path in [core, *paths] for arg in ("-P", str(path))]
            command = [*trace_cmd, "-f", "-qq", "-ttt", "-T", "-s", "0", "-y", "-o", str(prefix),
                       "-e", f"trace={syscalls}", *(filters if trace != "lookup" else []), *argv]
            result["trace_argv"] = command
        print(f"running {case}", flush=True)
        exit_code, seconds, rss, samples = run_cli(command, work, env, core, stdout, stderr, bool(trace))
        stdout_bytes = stdout.read_bytes()
        stderr_bytes = stderr.read_bytes()
        result["cli_streams"] = {"stdout_hex": stdout_bytes.hex(), "stderr_hex": stderr_bytes.hex()}
        message = json.loads(stdout_bytes)
        error = message.get("error", {})
        result.update(exit=exit_code, elapsed_seconds=seconds, rss_peak_kib=rss[0],
                      core_rss_peak_kib=rss[1], rss_samples=samples,
                      code=error.get("code"), stage=error.get("phase"))
        published = None
        if exit_code == 0:
            published = json.loads(message["value"]["value"])
        after = sha(output) if output.is_file() else None
        payload = embedded(output) if after else None
        identity_sha = sha_bytes(payload) if payload else None
        result["after"] = {"exe_sha256": after, "cache": cache_snapshot(work), "temps": temps(work),
                           "identity_sha256": identity_sha}
        if after:
            executed = subprocess.run([output], cwd=work, capture_output=True, timeout=30)
            result["run"] = {"argv": [str(output)], "exit": executed.returncode,
                             "stdout_hex": executed.stdout.hex(), "stderr_hex": executed.stderr.hex()}
        if published:
            assert published["identity_sha256"] == identity_sha
            name = f"{case}.identity.json"
            if len(payload) >= CAP:
                name += ".gz"
                payload = gzip.compress(payload, mtime=0)
            (receipt / name).write_bytes(payload)
            result.update(status="success", identity_file=name, cache_hit=published["cache_hit"])
        else:
            result["status"] = "rejected" if exit_code == 2 and error else "failed"
        if trace:
            result["trace"] = traced_files(prefix, core, trace, receipt, case)
        summary["records"].append(result)
        write_json(receipt / "summary.json", summary)
        print(f"{case}: exit={exit_code} {result['code']} {result['stage']} {seconds:.3f}s", flush=True)

    run("roots-64", {"roots": 64, "empty_fixture_roots": 62})
    run("roots-64-hit", {"roots": 64, "empty_fixture_roots": 62})
    front, last = fixtures[0], fixtures[61]

    def sparse(path, size):
        with path.open("wb") as handle:
            handle.truncate(size)
        stat = path.stat()
        assert (stat.st_size, stat.st_blocks) == (size, 0)
        return {"path": str(path), "st_size": stat.st_size, "st_blocks": stat.st_blocks}

    full = front / "a-sparse.bin"
    tail = front / "z-over.bin"
    stat = sparse(full, BYTES)
    tail.write_bytes(b"x")
    run("bytes-over", {"sparse": stat, "tail": {"path": str(tail), "st_size": tail.stat().st_size},
                       "fixed_bytes_before": 0},
        trace="bytes", paths=(full, tail))
    full.unlink()
    tail.unlink()

    add = 20_000 - nodes
    assert add > 0
    for i in range(add):
        (front / f"e{i:05}").touch(exist_ok=False)
    run("entries-20000", {"fixed_entries": nodes, "fixture_entries": add})
    for path in front.iterdir():
        path.unlink()

    leaf = front.joinpath(*(f"d{i:02}" for i in range(1, 17)), "leaf")
    leaf.parent.mkdir(parents=True)
    leaf.touch()
    run("depth-16", {"root": str(front), "depth": 16, "leaf": str(leaf.relative_to(front))})
    shutil.rmtree(front)
    front.mkdir()

    remainder = last / "sparse-at-budget.bin"
    assert 0 < BYTES - size < BYTES
    stat = sparse(remainder, BYTES - size)
    run("bytes-exact", {"sparse": stat, "fixed_bytes_before": size},
        trace="bytes", paths=(remainder,))
    remainder.unlink()

    repeat, padding = divmod(LOOKUPS - sum(baseline_count.values()), 128)
    assert 0 < repeat < 512 and 0 < padding < 128
    pad_root = directories[(padding-1)//2]
    assert pad_root in fixtures, "padding archive must be on a temporary root"
    extension = "so" if padding % 2 else "a"
    (last / f"lib{HIT}.a").write_bytes(ARCHIVE)
    (pad_root / f"lib{PAD}.{extension}").write_bytes(ARCHIVE)
    wrapper = front / "libc.so"

    def lookup(case, references):
        input_script = "INPUT ( " + str(fixed_roots[0] / "libc.so") + " " + " ".join(references) + " )\n"
        wrapper.write_text(input_script, encoding="ascii")
        run(case, {"script_path": str(wrapper), "script_text": input_script,
                   "script_bytes": wrapper.stat().st_size, "script_tokens": len(references) + 4,
                   "late_hits": references.count(f"-l{HIT}"), "padding_hits": references.count(f"-l{PAD}"),
                   "missing_refs": references.count(f"-l{MISS}"), "pad_root": str(pad_root),
                   "pad_archive": f"lib{PAD}.{extension}", "empty_archive_bytes": len(ARCHIVE)},
            trace="lookup")

    lookup("lookups-all-missing", [f"-l{MISS}"] * 513)
    hits = [f"-l{HIT}"] * repeat + [f"-l{PAD}"]
    lookup("lookups-65536", hits)
    lookup("lookups-over", [*hits, f"-l{MISS}"])
    wrapper.unlink()
    (last / f"lib{HIT}.a").unlink()
    (pad_root / f"lib{PAD}.{extension}").unlink()

    builds["65"] = make_candidate("65", snapshot, manifest, [*directories, fixtures[62]],
                                  root, receipt, build_env)
    run("roots-65", {"roots": 65, "empty_fixture_roots": 63}, profile="65",
        trace="roots", paths=(front,))
    assert [inventory(path) for path in fixed_roots] == fixed


def main():
    if sys.flags.optimize:
        raise SystemExit("probe requires Python without optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, required=True, help="fresh, empty output directory")
    parser.add_argument("--checkout-git", type=Path, help="host git.exe for a mounted Windows checkout")
    parser.add_argument("--strace", type=Path, default=Path("/usr/bin/strace"))
    parser.add_argument("--strace-lib", type=Path, help="library directory for an extracted strace")
    args = parser.parse_args()
    assert platform.system() == "Linux" and platform.machine() == "x86_64"
    assert "microsoft" in platform.release().lower(), platform.release()
    receipt = args.receipt.resolve()
    assert not receipt.exists() or (receipt.is_dir() and not any(receipt.iterdir())), receipt
    checkout_head = checked_checkout(args.checkout_git)
    receipt.mkdir(parents=True, exist_ok=True)
    fixed_bytes = git("show", f"{HEAD}:{MANIFEST}")
    assert fixed_bytes == (REPO / MANIFEST).read_bytes().replace(b"\r\n", b"\n")
    manifest = json.loads(fixed_bytes)
    legacy = json.loads((OLD / "summary.json").read_bytes())
    assert (manifest["llvm"], manifest["host"]) == ("23.1.7", "linux-x86_64")
    materials = material_digests(manifest)
    assert sha(RUNTIME) == legacy["runtime_sha256"] and materials == legacy["materials_sha256"]
    assert sha_bytes(git("show", f"{HEAD}:{SOURCE}")) == legacy["source_sha256"]
    trace_cmd = [str(args.strace.resolve(strict=True))]
    if args.strace_lib:
        trace_cmd = ["/lib64/ld-linux-x86-64.so.2", "--library-path",
                     str(args.strace_lib.resolve(strict=True)), *trace_cmd]
    root = Path(tempfile.mkdtemp(prefix="xiao-r8-admit-", dir="/root")).resolve()
    summary = {
        "schema_version": 2, "batch": "23C-R8-ADMIT", "head": HEAD,
        "checkout_head": checkout_head, "checkout_path": str(REPO), "trace_command": trace_cmd,
        "checkout_git": str(args.checkout_git or "git"),
        "platform": "WSL Linux x86_64", "kernel": platform.release(),
        "distribution": platform.freedesktop_os_release()["PRETTY_NAME"],
        "run_started_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "work_root": str(root), "complete": False, "candidates": {}, "records": [],
        "release_authorized": False,
        "fixed_manifest_sha256": sha_bytes(fixed_bytes), "materials_sha256": materials,
        "runtime_path": str(RUNTIME), "runtime_sha256": legacy["runtime_sha256"],
        "source": SOURCE, "source_sha256": legacy["source_sha256"],
        "prior_evidence": {name: sha_bytes((OLD / name).read_bytes().replace(b"\r\n", b"\n"))
                           for name in ("summary.json", "baseline-miss.identity.json", "verify.py")},
        "not_run": {"fla": "all WSL cases use the authorized -sub entry point",
                    "windows_cli": "candidate and fixtures are WSL Linux x86_64",
                    "macos_cli": "candidate and fixtures are WSL Linux x86_64"},
        "rss_sampling": {"sleep_ms": 25, "lower_bound": True,
                         "method": "polled /proc VmRSS, CLI process tree excluding strace; separate core"},
    }
    try:
        summary["versions"] = {name: subprocess.check_output(command, text=True, timeout=20).splitlines()[0]
                               for name, command in {"bun": [BUN, "--version"],
                                                     "rustc": [RUSTC, "--version"],
                                                     "strace": [*trace_cmd, "-V"]}.items()}
        archive = git_archive()
        summary["archive_sha256"] = sha_bytes(archive)
        archive_path = root / "source.tar"
        archive_path.write_bytes(archive)
        del archive
        snapshot = root / "xiao"
        with tarfile.open(archive_path) as tar:
            tar.extractall(snapshot, filter="data")
        archive_path.unlink()
        assert (snapshot / MANIFEST).read_bytes() == fixed_bytes
        assert TARGET.is_dir(), TARGET
        build_env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET), CARGO_BUILD_JOBS="2",
                         CARGO_PROFILE_DEV_OPT_LEVEL="1",
                         PATH=f"/root/.cargo/bin:{os.environ['PATH']}")
        cli_env = {key: val for key, val in os.environ.items() if not key.startswith("XIAO_")}
        tools = {item["role"]: item["path"] for item in manifest["files"]}
        cli_env.update(XIAO_RUNTIME_LIBRARY=str(RUNTIME), XIAO_RUSTC=RUSTC, NO_COLOR="1",
                       XIAO_CLANG=tools["clang"], XIAO_LLVM_AS=tools["llvm-as"],
                       XIAO_LLC=tools["llc"], XIAO_OPT=tools["opt"],
                       PATH=f"{Path(BUN).parent}:/root/.cargo/bin:{Path(tools['opt']).parent}:{os.environ['PATH']}")
        cases(summary, receipt, root, snapshot, cli_env, build_env, manifest, trace_cmd)
        assert material_digests(manifest) == materials
        assert sha(RUNTIME) == summary["runtime_sha256"]
        summary["fixed_materials_unchanged"] = True
        summary["complete"] = True
    finally:
        shutil.rmtree(root)
        write_json(receipt / "cleanup.json", {"work_root": str(root), "removed": not root.exists(),
                                             "shared_target": str(TARGET),
                                             "shared_target_reused": TARGET.is_dir()})
        summary["artifacts"] = {p.name: sha(p) for p in sorted(receipt.iterdir())
                                if p.is_file() and p.name != "summary.json"}
        write_json(receipt / "summary.json", summary)
        oversized = [p.name for p in receipt.iterdir() if p.stat().st_size >= CAP]
        assert not oversized, oversized


if __name__ == "__main__":
    main()
