"""Run the draft stdlib evidence suites with local LLVM tools and a built release Runtime."""

import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[2]
TARGETS = {
    "x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-apple-darwin",
}
DRIVER_TESTS = {
    "20o_b5_carrier": (),
    "20o_b5_tutorial": (),
    "26_archive": (),
    "26_complex_linalg": (),
    "26_native_module_imports": (),
    "26_unicode": ("unicode_all_scalars_vm", "unicode_all_scalars_native"),
    "26_yaml": ("large_utf8_and_node_limits", "yaml_large_quotas_native", "yaml_large_quotas_peak_rss_linux"),
    "27_stdlib_evidence": ("draft_workload_samples", "linalg_exact_path_samples"),
}
EXTENDED = (
    ("26_yaml", "large_utf8_and_node_limits"),
    ("26_yaml", "yaml_large_quotas_native"),
    ("26_unicode", "unicode_all_scalars_vm"),
    ("26_unicode", "unicode_all_scalars_native"),
)


def file_identity(path):
    with path.open("rb") as stream:
        return {"bytes": path.stat().st_size, "sha256": hashlib.file_digest(stream, "sha256").hexdigest()}


def source_identity(git):
    head = subprocess.check_output([git, "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    roots = ["core/rust", "stdlib", "tests/fixtures/docs", "docs/UseDocs", "tools/gates", "tools/unicode"]
    diff = subprocess.check_output([git, "-c", "core.safecrlf=false", "diff", "--binary", "HEAD", "--", *roots], cwd=ROOT)
    new = subprocess.check_output(
        [git, "ls-files", "--others", "--exclude-standard", "-z", "--", *roots], cwd=ROOT,
    ).decode("utf-8").split("\0")
    return {
        "head": head,
        "diff_sha256": hashlib.sha256(diff).hexdigest(),
        "untracked": {name: file_identity(ROOT / name) for name in new if name},
    }


def run(options):
    output = options.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    scratch = (options.scratch or output / "scratch").resolve()
    scratch.mkdir(parents=True, exist_ok=True)
    target_dir = (options.target_dir or output / "target").resolve()
    target_dir.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    for key in ("XIAO_ACTIVE_ENV", "XIAO_B5C_TASK", "XIAO_STDLIB27_TASK"):
        env.pop(key, None)
    env.update(
        TMP=str(scratch), TEMP=str(scratch), TMPDIR=str(scratch),
        CARGO_TARGET_DIR=str(target_dir), XIAO_HOME=str(output / "home"),
        XIAO_STDLIB_ROOT=str(ROOT / "stdlib"),
        XIAO_B5C_EVIDENCE=str(output / "b5-carrier"),
        XIAO_STDLIB27_EVIDENCE=str(output / "stdlib-carriers"),
    )
    if options.offline:
        env["CARGO_NET_OFFLINE"] = "true"

    receipt = {"started_utc": datetime.now(timezone.utc).isoformat(), "suite": options.suite,
               "os": platform.platform(), "source": source_identity(options.git), "commands": []}
    receipt_path = output / "receipt.json"

    def save():
        receipt_path.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")

    def execute(label, command, *, test=False):
        argv = [str(arg) for arg in command]
        path = output / f"{label}.log"
        print(f"[{label}] {subprocess.list2cmdline(argv)}", flush=True)
        started = time.monotonic()
        with path.open("wb") as stream:
            result = subprocess.run(argv, env=env, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
        elapsed = time.monotonic() - started
        row = {"label": label, "command": argv, "exit_code": result.returncode,
               "elapsed_seconds": round(elapsed, 3), "log": path.name}
        if test:
            statuses = re.findall(rb"test result: .*?\. (\d+) passed;", path.read_bytes())
            row["passed"] = sum(map(int, statuses))
        receipt["commands"].append(row)
        save()
        print(f"[{label}] exit {result.returncode} in {elapsed:.1f}s → {path.name}", flush=True)
        return path

    rust = execute("rustc", ["rustc", "-vV"]).read_text(encoding="utf-8")
    triple = next(line.removeprefix("host: ") for line in rust.splitlines() if line.startswith("host: "))
    if triple not in TARGETS:
        raise SystemExit(f"Unsupported host for this evidence matrix: {triple}")
    receipt["target"] = triple
    env["XIAO_TARGET_TRIPLE"] = triple
    windows = triple.endswith("windows-msvc")
    executable_suffix = ".exe" if windows else ""
    for key, name in [("XIAO_CLANG", "clang"), ("XIAO_LLVM_AS", "llvm-as"), ("XIAO_LLC", "llc")]:
        binary = options.llvm_bin.resolve() / f"{name}{options.llvm_suffix}{executable_suffix}"
        if not binary.is_file():
            raise SystemExit(f"Missing LLVM tool: {binary}")
        env[key] = str(binary)
        execute(name, [binary, "--version"])

    cargo = ["--locked", "--release", "--manifest-path", "core/rust/Cargo.toml", "-j", str(options.jobs)]
    execute("runtime-build", ["cargo", "build", *cargo, "-p", "xiao-runtime"])
    if receipt["commands"][-1]["exit_code"]:
        return 1
    built_runtime = target_dir / "release" / ("xiao_runtime.lib" if windows else "libxiao_runtime.a")
    runtime_identity = file_identity(built_runtime)
    runtime = built_runtime
    if options.scratch:
        runtime = Path(tempfile.mkdtemp(prefix="stdlib-runtime-", dir=scratch)) / built_runtime.name
        shutil.copyfile(built_runtime, runtime)
        if file_identity(runtime) != runtime_identity:
            raise SystemExit("Release Runtime copy changed identity")
    receipt["runtime"] = {"path": str(runtime), "built_path": str(built_runtime), **runtime_identity}
    env["XIAO_RUNTIME_LIBRARY"] = str(runtime)

    def driver(test, *args, name=None):
        label = f"{test}-{name}" if name else test
        filters = [name, "--ignored", "--exact"] if name else list(args)
        execute(label, ["cargo", "test", *cargo, "-p", "xiao-driver", "--test", test, "--",
                        "--nocapture", "--test-threads=1", *filters], test=True)

    if options.suite in ("all", "core"):
        for test, skipped in DRIVER_TESTS.items():
            driver(test, "--include-ignored", *(f"--skip={name}" for name in skipped))
        execute("runtime-statistics", ["cargo", "test", *cargo, "-p", "xiao-runtime", "--lib",
                                       "statistics", "--", "--test-threads=1"], test=True)
    if options.suite in ("all", "extended"):
        if options.ucd:
            execute("unicode-ucd", ["node", "tools/unicode/verify-ucd.mjs", options.ucd])
        for test, name in EXTENDED:
            driver(test, name=name)
    if options.suite in ("all", "performance"):
        driver("27_stdlib_evidence", name="draft_workload_samples")
        driver("27_stdlib_evidence", name="linalg_exact_path_samples")

    receipt["same_runtime"] = file_identity(runtime) == file_identity(built_runtime) == runtime_identity
    receipt["same_source"] = source_identity(options.git) == receipt["source"]
    receipt["success"] = receipt["same_runtime"] and receipt["same_source"] and all(
        row["exit_code"] == 0 and row.get("passed", 1) > 0 for row in receipt["commands"]
    )
    save()
    return 0 if receipt["success"] else 1


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--llvm-bin", type=Path, required=True)
    parser.add_argument("--llvm-suffix", default="", help="e.g. --llvm-suffix=-23 for /usr/bin tools")
    parser.add_argument("--output", type=Path, required=True, help="new directory for logs and receipts")
    parser.add_argument("--target-dir", type=Path, help="reuse an existing Cargo build directory")
    parser.add_argument("--scratch", type=Path, help="filesystem for test temporary files")
    parser.add_argument("--suite", choices=("all", "core", "extended", "performance"), default="all")
    parser.add_argument("--ucd", help="local UCD 17 data directory or --ucd=--fetch, with Node available")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--git", default="git", help="use git.exe in a Windows-created worktree from WSL")
    parser.add_argument("--offline", action="store_true")
    sys.exit(run(parser.parse_args()))
