"""Manual 27 archive evidence runner for macOS (and other hosts); never fakes results."""
import argparse
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
FIXTURES = REPO / "tests/fixtures/docs/archive"
FIXTURE_NAMES = (
    "python-empty.tar",
    "python-empty.zip",
    "python-large.zip",
    "python-nested.tar",
    "python-nested.zip",
    "python-ratio.zip",
    "python-store.zip",
    "python.tar",
    "python.zip",
)
CARGO = "cargo"
MANIFEST = ["--offline", "--locked", "--manifest-path", "core/rust/Cargo.toml"]


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1 << 16), b""):
            digest.update(chunk)
    return digest.hexdigest()


def command(argv, cwd=REPO, env=None):
    try:
        completed = subprocess.run(
            argv, cwd=cwd, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace"
        )
        return completed.returncode, completed.stdout, completed.stderr
    except FileNotFoundError as error:
        return 127, "", f"{error}\n"


def rss_lines(text):
    lines = []
    for line in text.splitlines():
        at = line.find("archive-rss ")
        if at >= 0:
            lines.append(line[at:].strip())
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--llvm-bin", type=Path)
    parser.add_argument("--skip-native", action="store_true")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--python", default=sys.executable)
    args = parser.parse_args()
    out = args.output.resolve()
    if out.exists() and any(out.iterdir()):
        raise SystemExit(f"output directory must be new or empty: {out}")
    out.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env.pop("XIAO_ARCHIVE_BUDGET_CHILD", None)
    env["CARGO_BUILD_JOBS"] = str(args.jobs)
    env["RUST_TEST_THREADS"] = "4"
    env.setdefault("RUSTUP_TOOLCHAIN", "1.96.0")
    env["XIAO_ARCHIVE_PYTHON"] = str(args.python)
    checks = []

    def run(name, argv, extra=None, timeout=None):
        started = time.monotonic()
        log = out / f"{name}.log"
        with log.open("w", encoding="utf-8", newline="\n") as stream:
            stream.write("argv=" + repr(argv) + "\n")
            stream.write("env_overrides=" + repr(extra or {}) + "\n")
            stream.flush()
            try:
                completed = subprocess.run(
                    argv,
                    cwd=REPO,
                    env=env | (extra or {}),
                    stdout=stream,
                    stderr=subprocess.STDOUT,
                    timeout=timeout,
                    check=False,
                )
                code = completed.returncode
            except subprocess.TimeoutExpired:
                stream.write(f"\nTIMEOUT after {timeout}s\n")
                code = 124
        entry = {
            "status": "passed" if code == 0 else "failed",
            "exit": code,
            "seconds": round(time.monotonic() - started, 3),
            "log": log.name,
            "argv": argv,
        }
        checks.append(entry)
        return entry

    def cargo(*parts):
        return [CARGO, parts[0], *MANIFEST, "-j", str(args.jobs), *parts[1:]]

    versions = {}
    for name, argv in [
        ("uname", ["uname", "-a"]),
        ("rustc", ["rustc", "-vV"]),
        ("cargo", [CARGO, "--version"]),
        ("python", [str(args.python), "--version"]),
        ("git-revision", ["git", "rev-parse", "HEAD"]),
        ("git-status", ["git", "status", "--short"]),
    ]:
        code, stdout, stderr = command(argv, env=env)
        versions[name] = {
            "exit": code,
            "stdout": stdout.strip(),
            "stderr": stderr.strip(),
        }
    versions["platform"] = {
        "system": platform.system(),
        "machine": platform.machine(),
        "release": platform.release(),
        "python": platform.python_version(),
    }
    fixture_hashes = {name: sha256(FIXTURES / name) for name in FIXTURE_NAMES}
    versions["fixture_sha256"] = fixture_hashes

    runtime = run("runtime-archive", cargo(
        "test", "-p", "xiao-runtime", "--lib", "archive", "--", "--include-ignored", "--nocapture"
    ))
    runtime_log = (out / "runtime-archive.log").read_text(encoding="utf-8", errors="replace")
    rss = rss_lines(runtime_log)
    runtime["rss"] = rss
    runtime["test_results"] = [
        line.strip() for line in runtime_log.splitlines() if "test result:" in line
    ]

    rss_checks = {}
    for name in [
        "streaming_64_mib_member_peak_resident",
        "concurrent_file_calls_peak_resident",
        "process_private_budget_is_shared_by_calls",
    ]:
        test = f"archive::tests::measure::{name}"
        entry = run(f"rss-{name}", cargo(
            "test", "-p", "xiao-runtime", "--lib", "--", "--exact", test,
            "--include-ignored", "--nocapture", "--test-threads=1",
        ))
        log = (out / f"rss-{name}.log").read_text(encoding="utf-8", errors="replace")
        entry["rss"] = rss_lines(log)
        rss_checks[name] = entry

    driver = run("driver-26-archive", cargo(
        "test", "-p", "xiao-driver", "--test", "26_archive"
    ))
    codegen = run("codegen-archive-component", cargo(
        "test", "-p", "xiao-codegen-llvm", "--lib", "--",
        "--exact",
        "artifact::archive_tests::archive_runtime_symbols_map_and_missing_component_is_rejected",
    ))

    # Python 夹具在独立空目录重建后与仓库字节逐项比较。
    fixture_dir = out / "fixture-rebuild"
    fixture_dir.mkdir()
    shutil.copyfile(FIXTURES / "fixtures.py", fixture_dir / "fixtures.py")
    code, rebuilt_stdout, rebuilt_stderr = command(
        [str(args.python), "-I", "fixtures.py"], cwd=fixture_dir, env=env
    )
    fixture_record = {
        "status": "passed" if code == 0 else "failed",
        "exit": code,
        "stdout": rebuilt_stdout.strip(),
        "stderr": rebuilt_stderr.strip(),
        "files": {},
    }
    if code == 0:
        for name in FIXTURE_NAMES:
            rebuilt = fixture_dir / name
            if not rebuilt.is_file() or rebuilt.read_bytes() != (FIXTURES / name).read_bytes():
                fixture_record["status"] = "failed"
                fixture_record["files"][name] = "differs"
            else:
                fixture_record["files"][name] = fixture_hashes[name]
    checks.append({"status": fixture_record["status"], "fixture_check": fixture_record})

    native_tools = {}
    if args.skip_native:
        native_checks = [
            {"id": "runtime-native-build", "status": "not_run", "reason": "--skip-native"},
            {"id": "driver-native-o0-o3", "status": "not_run", "reason": "--skip-native"},
        ]
    elif args.llvm_bin is None:
        native_checks = [
            {"id": "runtime-native-build", "status": "not_run", "reason": "missing --llvm-bin"},
            {"id": "driver-native-o0-o3", "status": "not_run", "reason": "missing --llvm-bin"},
        ]
    else:
        llvm = args.llvm_bin.resolve()
        tools = {
            "XIAO_CLANG": "clang",
            "XIAO_LLVM_AS": "llvm-as",
            "XIAO_LLC": "llc",
        }
        missing = [tool for tool in tools.values() if not (llvm / tool).is_file()]
        if missing:
            native_checks = [
                {"id": "runtime-native-build", "status": "not_run", "reason": f"missing {missing}"},
                {"id": "driver-native-o0-o3", "status": "not_run", "reason": f"missing {missing}"},
            ]
        else:
            for tool in tools.values():
                code, stdout, stderr = command([str(llvm / tool), "--version"], env=env)
                native_tools[tool] = {"exit": code, "stdout": stdout.strip(), "stderr": stderr.strip()}
            built = run("runtime-release", cargo("build", "--release", "-p", "xiao-runtime"))
            native_checks = [
                {
                    "id": "runtime-native-build",
                    "status": built["status"],
                    "log": built["log"],
                }
            ]
            if built["status"] == "passed":
                target_dir = Path(env.get("CARGO_TARGET_DIR", "core/rust/target"))
                if not target_dir.is_absolute():
                    target_dir = REPO / target_dir
                library = target_dir.resolve() / "release" / "libxiao_runtime.a"
                extra = {key: str(llvm / tool) for key, tool in tools.items()}
                extra["XIAO_RUNTIME_LIBRARY"] = str(library)
                native = run("driver-native-o0-o3", cargo(
                    "test", "-p", "xiao-driver", "--test", "26_archive", "--",
                    "--ignored", "--exact", "archive_native_o0_o3", "--nocapture",
                ), extra=extra)
                native_checks.append({
                    "id": "driver-native-o0-o3",
                    "status": native["status"],
                    "log": native["log"],
                })
            else:
                native_checks.append({
                    "id": "driver-native-o0-o3",
                    "status": "not_run",
                    "reason": "release runtime build failed",
                })

    checklist = [
        {"id": "version-identity", "status": "recorded"},
        {"id": "runtime-archive-unit-and-rss", "status": runtime["status"], "log": runtime["log"]},
    ]
    checklist.extend(
        {"id": f"rss-{name}", "status": entry["status"], "log": entry["log"]}
        for name, entry in rss_checks.items()
    )
    checklist.extend([
        {"id": "driver-26-archive", "status": driver["status"], "log": driver["log"]},
        {"id": "codegen-archive-component", "status": codegen["status"], "log": codegen["log"]},
        {"id": "python-fixtures-deterministic", "status": fixture_record["status"]},
    ])
    checklist.extend(native_checks)
    required = [item for item in checklist if item["id"] != "version-identity"]
    overall = "passed" if required and all(item["status"] == "passed" for item in required) else "incomplete"
    summary = {
        "stage": "27-archive-hardening",
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "status": overall,
        "versions": versions,
        "native_tools": native_tools,
        "checks": checks,
        "checklist": checklist,
        "rss": rss,
        "rss_isolated": {name: entry["rss"] for name, entry in rss_checks.items()},
        "fixture_rebuild": fixture_record,
        "notes": [
            "macOS ARM64 workflow 由 .github/workflows/archive-macos.yml 手动触发；本脚本不伪造平台结果。",
            "RSS 读数来自进程 OS 峰值驻留；独立用例在全新测试进程中测量。",
        ],
    }
    (out / "summary.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False, sort_keys=True) + "\n",
        encoding="utf-8",
        newline="\n",
    )
    (out / "checklist.json").write_text(
        json.dumps(checklist, indent=2, ensure_ascii=False, sort_keys=True) + "\n",
        encoding="utf-8",
        newline="\n",
    )
    print(json.dumps({"status": overall, "checklist": checklist}, ensure_ascii=False))
    return 0 if overall == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
