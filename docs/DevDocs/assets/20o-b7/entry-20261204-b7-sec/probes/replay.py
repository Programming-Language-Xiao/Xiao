"""在 Windows x64 上重跑 B7 精确入口并保存退出码和原始输出。"""

from datetime import datetime, timezone
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess


RECEIPT = Path(__file__).resolve().parents[1]
REPO = RECEIPT.parents[4]
LOGS = RECEIPT / "logs"
WORK = REPO / "target/b7-sec"
RELEASE = REPO / "core/rust/target/release"
MODULES = ("hash", "hmac", "csprng", "aead", "tls")
RUNTIME = "x86_64-pc-windows-msvc"
CARGO = ["cargo", "+1.96.0"]
MANIFEST = ["--offline", "--locked", "--manifest-path", "core/rust/Cargo.toml"]


def save_json(path, payload):
    path.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def digest(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def environment():
    env = {key: value for key, value in os.environ.items()
           if not key.startswith("RUST_BIGDECIMAL_") and key != "XIAO_ACTIVE_ENV"}
    vswhere = Path(env["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
    vcvars = env.get("XIAO_B7_SEC_VCVARS64")
    if not vcvars:
        install = subprocess.check_output(
            [str(vswhere), "-latest", "-products", "*", "-requires",
             "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property",
             "installationPath"], text=True, env=env, timeout=30,
        ).strip()
        vcvars = str(Path(install) / "VC/Auxiliary/Build/vcvars64.bat")
    setup = subprocess.check_output(f'cmd.exe /d /s /c ""{vcvars}" >nul && set"',
                                    env=env, timeout=60)
    for line in setup.decode("oem", errors="replace").splitlines():
        key, separator, value = line.partition("=")
        if key and separator:
            env[key.upper()] = value
    env.update(CARGO_TERM_COLOR="never", CARGO_TARGET_DIR=str(RELEASE.parent),
               XIAO_TARGET_TRIPLE=RUNTIME, XIAO_STDLIB_ROOT=str(REPO / "stdlib"),
               XIAO_RUNTIME_LIBRARY=str(RELEASE / "xiao_runtime.lib"),
               XIAO_B7_TUTORIAL_EVIDENCE=str(WORK / "tutorials"))
    for key, tool in (("XIAO_CLANG", "clang"), ("XIAO_LLVM_AS", "llvm-as"), ("XIAO_LLC", "llc")):
        env[key] = env.get(key) or shutil.which(tool, path=env["PATH"])
        assert env[key], tool
    return env


def run(name, command, env, prefix="exact"):
    stamp = datetime.now(timezone.utc).isoformat()
    print(name, flush=True)
    result = subprocess.run(command, cwd=REPO, env=env, capture_output=True, timeout=1200)
    path = LOGS / f"{prefix}-{name}"
    path.with_suffix(".stdout.log").write_bytes(result.stdout)
    path.with_suffix(".stderr.log").write_bytes(result.stderr)
    match = re.search(rb"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", result.stdout)
    counts = [int(value) for value in match.groups()] if match else None
    return {
        "name": name, "utc": stamp, "command": [str(arg) for arg in command],
        "exit": result.returncode, "counts_passed_failed_ignored": counts,
        "stdout": path.with_suffix(".stdout.log").name,
        "stderr": path.with_suffix(".stderr.log").name,
    }


def selectors():
    for module in MODULES:
        yield module, "xiao-runtime", ["--lib"], f"{module}::tests::frozen_contract", False
    for name in ("request_owner_and_generation", "request_limits_and_cancellation",
                 "output_allocation_can_retry", "capability_precedes_checkpoint"):
        yield name, "xiao-runtime", ["--lib"], f"crypto_vm::tests::b7_{name}", False
    for name in ("owned_borrowed_and_boundaries", "output_allocation_can_retry",
                 "tls_queue_and_deadline"):
        yield f"abi_{name}", "xiao-runtime", ["--lib"], f"abi_crypto::tests::b7b_abi_{name}", False
    for name in (*[f"{module}_tutorial_vm" for module in MODULES], "types_ir_tac",
                 "driver_capabilities", "handle_type_boundaries", "handle_lifecycle_vm",
                 "dual_imports_and_isolation"):
        yield f"vm_{name}", "xiao-driver", ["--test", "20o_b7_vm"], f"b7_{name}", False
    for name in ("archive_required_capabilities", "types_ir_tac_native",
                 "native_product_preflight_and_metadata"):
        yield name, "xiao-driver", ["--test", "20o_b7_carrier"], f"b7b_{name}", name.startswith("native_")
    for module in MODULES:
        for backend in ("vm", "native"):
            name = f"{module}_tutorial_{backend}"
            yield f"b7b_{name}", "xiao-driver", ["--test", "20o_b7_tutorial"], f"b7b_{name}", backend == "native"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only", help="仅重跑指定的入口名称")
    parser.add_argument("--dev-kernels", action="store_true", help="五个内核再跑开发配置")
    args = parser.parse_args()
    LOGS.mkdir(exist_ok=True)
    WORK.mkdir(parents=True, exist_ok=True)
    env = environment()
    assert subprocess.check_output(["rustc", "+1.96.0", "-vV"], text=True).count(f"host: {RUNTIME}") == 1
    build = run("runtime-release", CARGO + ["build", "--release", *MANIFEST,
                "-p", "xiao-runtime", "--message-format=json-render-diagnostics"], env)
    document = {"release_build": build, "target": RUNTIME, "tests": []}
    if build["exit"]:
        save_json(LOGS / "replay.json", document)
        return 1
    runtime = Path(env["XIAO_RUNTIME_LIBRARY"])
    document["runtime"] = {"path": str(runtime.relative_to(REPO)), "sha256": digest(runtime)}
    for name, package, target, selector, ignored in selectors():
        if args.only and args.only != name:
            continue
        modes = ("release", "dev") if args.dev_kernels and name in MODULES else ("release",)
        for mode in modes:
            profile = ["--release"] if mode == "release" else []
            command = CARGO + ["test", *profile, *MANIFEST, "-p", package,
                               *target, selector, "--", "--exact"]
            if ignored:
                command.append("--ignored")
            document["tests"].append(run(f"{mode}-{name}", command, env))
            save_json(LOGS / ("replay.json" if not args.only else f"replay-{args.only}.json"), document)
    return int(not document["tests"] or any(
        row["exit"] or row["counts_passed_failed_ignored"] != [1, 0, 0]
        for row in document["tests"]))


if __name__ == "__main__":
    raise SystemExit(main())
