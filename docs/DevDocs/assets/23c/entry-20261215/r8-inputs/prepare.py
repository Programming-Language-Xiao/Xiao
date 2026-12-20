"""Build an isolated WSL candidate for the R8 link-input CLI probe."""

import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import re
import shutil
import signal
import stat
import subprocess
import sys
import tarfile
import time

sys.dont_write_bytecode = True

BATCH = "23C-R8-INPUTS"
HEAD = "9701d688802c2293c3d50499ade447acda4eb783"
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
ASSET_PATH = HERE.relative_to(REPO).as_posix()
MANIFEST = "core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json"
SOURCE = "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
CLI = "cli/ts/src/main.ts"
ARCHIVE_ARGS = ("-c", "core.autocrlf=false", "-c", "core.eol=lf", "-c", "tar.umask=0022",
                "archive", "--format=tar", HEAD, "--", ".cargo/config.toml", "core/rust", "stdlib")
PRODUCTION_INPUTS = (*ARCHIVE_ARGS[-3:], "cli/ts", "package.json", "bun.lock", SOURCE)
HOST_GIT = "/mnt/d/Program Dev/Git/ucrt64/bin/git.exe"
BUN = "/root/23b2-tools/bun-linux-x64/bun"
RUNTIME = "/root/23c2b-fixture-linux/libxiao_runtime.a"
RUSTC = "/root/.cargo/bin/rustc"
CARGO = "/root/.cargo/bin/cargo"
RUST_TARGET = "x86_64-unknown-linux-gnu"
BUILD_TIMEOUT = 2400
VERSION_TIMEOUT = 30
LIMIT = 512 * 1024**2
INVENTORY_LIMIT = 2 * 1024**3
MAX_EVIDENCE = 1024**2
NATIVE_PREFIX = "/usr/lib/x86_64-linux-gnu/Scrt1.o"
NATIVE_INPUTS = {
    "libc.so": "libc.so.6",
    "libdl.a": "libdl.a",
    "libgcc_s.so": "libgcc_s.so.1",
    "libm.so": "libm.so.6",
    "libpthread.a": "libpthread.a",
    "librt.a": "librt.a",
    "libutil.a": "libutil.a",
}
RUN_PATTERN = r"/root/xiao-r8-inputs-[a-f0-9]{8}"
MARKER = ".r8-inputs-owner"
OWNED = ("source", "source.tar", "target", "link-root", "cli", "scratch")
CAPTURE_SUPPORT = (".gitattributes", "prepare.py", "probe.py", "request-id.ts")
LOADER = "/lib64/ld-linux-x86-64.so.2"
STRACE_LIBS = "usr/lib/x86_64-linux-gnu"
STRACE_VERSION_PREFIX = "strace -- version 6.19"
STRACE_ROOT = "/root/r8-inputs-strace"
CLEANUP_PATHS = {
    "source": "source", "archive": "source.tar", "target": "target",
    "core": "target/debug/xiao-core", "link_root": "link-root", "work": "cli",
    "cache": "cli/.xiao-cache", "exe": "cli/sub-iterator",
    "fixture_standalone": "cli/standalone-over.o", "fixture_script": "cli/referenced-input.a",
    "fixture_leaf": "link-root/r8-leaf-over.o", "scratch": "scratch",
    "trace_staging": "scratch/strace", "cargo_log": "scratch/cargo.log",
    "prepare_record": "prepare.json", "marker": MARKER,
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def file_sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def json_bytes(value):
    return (json.dumps(value, ensure_ascii=True, sort_keys=True, indent=2, allow_nan=False) + "\n").encode()


def unique_json(data):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, f"duplicate JSON key: {key!r}")
            result[key] = value
        return result

    def reject(value):
        raise ValueError(f"nonfinite JSON constant: {value}")

    return json.loads(data.decode("utf-8") if isinstance(data, bytes) else data,
                      object_pairs_hook=pairs, parse_constant=reject)


def git(*args, program="git", repo=REPO):
    return subprocess.run([program, "-C", str(repo), *args], check=True, capture_output=True, timeout=180).stdout


def checkout_git_location(checkout_git=None):
    if checkout_git is None and sys.platform == "linux" and Path(HOST_GIT).is_file() and str(REPO).startswith("/mnt/d/"):
        checkout_git = HOST_GIT
    repo, program = REPO, checkout_git or "git"
    if sys.platform == "linux" and program.lower().endswith(".exe"):
        repo = subprocess.check_output(["wslpath", "-w", str(REPO)], text=True, timeout=10).strip()
    return program, repo


def check_checkout(checkout_git=None):
    program, repo = checkout_git_location(checkout_git)
    require(git("rev-parse", "HEAD", program=program, repo=repo).decode().strip() == HEAD,
            "checkout is not the pinned production HEAD")
    lines = git("--no-optional-locks", "status", "--porcelain=v1", "--untracked-files=normal",
                "--no-renames", program=program, repo=repo).decode().splitlines()
    allowed = {"?? .codex-tmp/", f"?? {ASSET_PATH}/"}
    require(set(lines) <= allowed, f"unexpected checkout status: {lines}")
    return lines


def repo_blob(path):
    return git("show", f"{HEAD}:{path}")


def canonical_archive(archive):
    seen = set()
    manifest = None
    for member in archive:
        require(member.name not in seen and (member.isfile() or member.isdir()), "unexpected archive member")
        seen.add(member.name)
        if member.isfile():
            if member.name == MANIFEST:
                manifest = archive.extractfile(member).read()
            if member.name.endswith((".rs", ".toml", ".json", ".xiao")):
                require(b"\r" not in archive.extractfile(member).read(), f"non-LF input: {member.name}")
    require(manifest is not None and manifest.endswith(b"\n"), "missing canonical manifest")
    return manifest, sum(member.isfile() for member in archive.getmembers())


def candidate_manifest(original, run):
    value = unique_json(original)
    old = json.dumps(value["link_directories"], indent=2).replace("\n", "\n  ").encode()
    old = b'"link_directories": ' + old
    new = b'"link_directories": [\n    "' + f"{run}/link-root".encode() + b'"\n  ]'
    require(original.count(old) == 1, "unexpected manifest serialization")
    candidate = original.replace(old, new)
    value["link_directories"] = [f"{run}/link-root"]
    require(unique_json(candidate) == value, "candidate changed more than link_directories")
    return candidate


def check_run_name(run):
    require(re.fullmatch(RUN_PATTERN, str(run)) is not None, f"unsafe run path: {run}")


def owned_run(run):
    check_run_name(run)
    require(run.resolve() == run, f"run is a symlink or alias: {run}")
    info = run.lstat()
    require(stat.S_ISDIR(info.st_mode) and info.st_uid == os.getuid() and stat.S_IMODE(info.st_mode) == 0o700,
            f"unsafe run owner or mode: {run}")
    flag = run / MARKER
    meta = flag.lstat()
    require(stat.S_ISREG(meta.st_mode) and meta.st_uid == os.getuid() and meta.st_nlink == 1
            and flag.read_bytes() == f"{BATCH}\n{run}\n".encode(), f"invalid run marker: {run}")


def cleanup_record(run):
    paths = {name: {"path": f"{run}/{rel}", "removed": True} for name, rel in CLEANUP_PATHS.items()}
    return {"run_dir": str(run), "removed": True, "paths": paths,
            "leftovers": [], "shared_target": None}


def clean_run(run):
    owned_run(run)
    shutil.rmtree(run)
    require(not os.path.lexists(run), "run directory remains")
    require(all(not os.path.lexists(f"{run}/{rel}") for rel in CLEANUP_PATHS.values()),
            "run cleanup incomplete")
    return cleanup_record(run)


def command_env(run):
    return {"HOME": "/root", "PATH": "/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin",
            "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TMPDIR": f"{run}/scratch"}


def cargo_env(run):
    return command_env(run) | {"CARGO_TARGET_DIR": f"{run}/target", "CARGO_PROFILE_DEV_OPT_LEVEL": "1",
                               "CARGO_BUILD_JOBS": "2", "CARGO_TERM_COLOR": "never", "RUSTC": RUSTC}


def cargo_argv(run):
    return [CARGO, "build", "--locked", "--offline", "--manifest-path", f"{run}/source/core/rust/Cargo.toml",
            "-p", "xiao-driver", "--bin", "xiao-core", "-j", "2"]


def elf_x64(prefix):
    return (len(prefix) >= 64 and prefix.startswith(b"\x7fELF\x02\x01\x01")
            and int.from_bytes(prefix[18:20], "little") == 62)


def run_logged(argv, cwd, env, timeout):
    started = time.monotonic_ns()
    process = subprocess.Popen(argv, cwd=cwd, env=env, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, start_new_session=True)
    try:
        out, err = process.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        process.communicate()
        raise
    elapsed = time.monotonic_ns() - started
    require(0 < elapsed <= timeout * 10**9, f"wall time exceeded {timeout} s: {argv}")
    result = subprocess.CompletedProcess(argv, process.returncode, out, err)
    return result, {"argv": argv, "cwd": str(cwd), "exit": result.returncode, "elapsed_ns": elapsed}


def stage_strace(run, strace_root):
    root = Path(strace_root)
    require(root.is_absolute() and root.resolve() == root and root.is_dir(),
            f"strace extraction directory missing: {root}")
    binary = root / "usr/bin/strace"
    libdir = root / STRACE_LIBS
    require(binary.is_file() and not binary.is_symlink() and libdir.is_dir(),
            f"strace extraction is incomplete: {root}")
    dest = run / "scratch/strace"
    (dest / "usr/bin").mkdir(parents=True)
    (dest / STRACE_LIBS).mkdir(parents=True)
    staged = []
    entries = [("usr/bin/strace", binary)]
    entries.extend((f"{STRACE_LIBS}/{path.name}", path) for path in sorted(libdir.iterdir()))
    for relative, origin in entries:
        require(origin.is_file(), f"strace input is not a regular file: {origin}")
        target = dest / relative
        shutil.copyfile(origin, target)
        target.chmod(0o555 if relative == "usr/bin/strace" else 0o444)
        staged.append({"path": str(target), "origin": str(origin.resolve()),
                       "bytes": target.stat().st_size, "sha256": file_sha(target)})
    loader = [LOADER, "--library-path", str(dest / STRACE_LIBS), str(dest / "usr/bin/strace")]
    result, row = run_logged([*loader, "-V"], run / "scratch", command_env(run), VERSION_TIMEOUT)
    text = result.stdout.decode("utf-8", errors="replace")
    require(result.returncode == 0 and text.startswith(STRACE_VERSION_PREFIX + "\n")
            and not result.stderr, f"strace version probe failed: {text!r} {result.stderr!r}")
    return {"source_root": str(root), "files": staged,
            "version": row | {"stdout": text, "stderr": result.stderr.decode()}}


def file_record(path):
    path = Path(path)
    return {"path": str(path), "bytes": path.stat().st_size, "sha256": file_sha(path)}


def prepare(run, checkout_git=None, strace_root=STRACE_ROOT):
    require(sys.platform == "linux" and os.uname().machine == "x86_64" and os.getuid() == 0
            and "microsoft" in os.uname().release.lower(), "prepare requires WSL x86_64 as root")
    check_run_name(run)
    check_checkout(checkout_git)
    require(run.parent.resolve() == run.parent, "run parent is an alias")
    run.mkdir(mode=0o700)
    try:
        (run / MARKER).write_bytes(f"{BATCH}\n{run}\n".encode())
    except BaseException:
        # The directory was just created exclusively by this process.
        (run / MARKER).unlink(missing_ok=True)
        run.rmdir()
        raise
    try:
        owned_run(run)
        source, scratch, root = (run / name for name in ("source", "scratch", "link-root"))
        for path in (source, scratch, root, run / "cli"):
            path.mkdir()
        archive_raw = git(*ARCHIVE_ARGS)
        (run / "source.tar").write_bytes(archive_raw)
        with tarfile.open(fileobj=io.BytesIO(archive_raw), mode="r:") as archive:
            original, count = canonical_archive(archive)
            archive.extractall(source, filter="data")
        require(original == repo_blob(MANIFEST) == (source / MANIFEST).read_bytes(), "source manifest mismatch")
        candidate = candidate_manifest(original, run)
        (source / MANIFEST).write_bytes(candidate)
        copied = {}
        for name, filename in NATIVE_INPUTS.items():
            origin = Path("/usr/lib/x86_64-linux-gnu") / filename
            path = root / name
            shutil.copyfile(origin, path)
            copied[name] = file_record(path) | {"origin": str(origin)}
            require(copied[name]["sha256"] == file_sha(origin), f"private root copy differs: {name}")
        inventory_bytes = sum(row["bytes"] for row in copied.values())
        require(inventory_bytes + LIMIT + 1 < INVENTORY_LIMIT, "inventory could reject before the script budget")
        strace = stage_strace(run, strace_root)
        version_records = {}
        for name, argv in (("cargo", [CARGO, "--version"]), ("rustc", [RUSTC, "-vV"])):
            result, row = run_logged(argv, source, cargo_env(run), VERSION_TIMEOUT)
            require(result.returncode == 0 and not result.stderr, f"{name} version probe failed: {result.stderr!r}")
            version_records[name] = row | {"stdout": result.stdout.decode(), "stderr": result.stderr.decode()}
        print(f"Building isolated candidate in {run}", flush=True)
        result, build = run_logged(cargo_argv(run), source, cargo_env(run), BUILD_TIMEOUT)
        log_header = (f"source_head {HEAD}\narchive_sha256 {sha(archive_raw)}\n"
                      f"candidate_manifest_sha256 {sha(candidate)}\ntarget_dir {run}/target\n").encode()
        log = log_header + result.stdout + result.stderr + f"cargo_exit {result.returncode}\n".encode()
        if result.returncode:
            print(log.decode(), file=sys.stderr)
            raise ValueError(f"Cargo failed with exit {result.returncode}")
        (scratch / "cargo.log").write_bytes(log)
        core = run / "target/debug/xiao-core"
        data = core.read_bytes()
        require(elf_x64(data) and len(data) >= 64 + len(candidate) and data.count(candidate) == 1,
                "candidate core ELF or embedded manifest differs")
        record = {
            "batch": BATCH, "checkout_head": HEAD, "run_dir": str(run),
            "archive": {"argv": list(ARCHIVE_ARGS), "sha256": sha(archive_raw), "bytes": len(archive_raw),
                        "files": count, "line_endings": "LF"},
            "original_manifest_sha256": sha(original), "candidate_manifest_sha256": sha(candidate),
            "private_root": copied, "inventory_base_bytes": inventory_bytes,
            "strace": strace,
            "build": build | {"env": cargo_env(run), "version_probes": version_records,
                              "target_mode": "isolated", "reused_target": False,
                              "profile": "dev", "opt_level": 1, "jobs": 2,
                              "core": {"path": str(core), "bytes": len(data), "sha256": sha(data),
                                       "elf_class": 64, "elf_machine": 62, "embedded_manifest_matches": True}},
        }
        (run / "prepare.json").write_bytes(json_bytes(record))
        print(json_bytes({"status": "prepared", "run_dir": str(run), "build": build["elapsed_ns"],
                          "inventory_base_bytes": inventory_bytes, "core": record["build"]["core"]}).decode(), end="")
    except BaseException:
        clean_run(run)
        raise


def main():
    require(__debug__, "prepare.py requires Python without optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", type=Path, required=True)
    parser.add_argument("--checkout-git")
    parser.add_argument("--strace-root", default=STRACE_ROOT)
    parser.add_argument("--cleanup", action="store_true")
    args = parser.parse_args()
    if args.cleanup:
        print(json_bytes(clean_run(args.run_dir)).decode(), end="")
    else:
        prepare(args.run_dir, args.checkout_git, args.strace_root)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(f"prepare: {error}")
