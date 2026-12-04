"""在指定提交的归档副本中运行精确用例，日志留在复审目录。"""

import os
from pathlib import Path
import shutil
import subprocess
import sys
from uuid import uuid4

import replay


original_selectors = replay.selectors
original_run = replay.run


def selectors():
    for name, package, target, selector, ignored in original_selectors():
        if selector.startswith("crypto_vm::"):
            selector = selector.replace("crypto_vm::", "crypto_intrinsics::platform::", 1)
        elif selector.startswith("abi_crypto::"):
            selector = f"abi::{selector}"
        yield name, package, target, selector, ignored
    yield ("previous_artifacts_rejected", "xiao-driver", ["--test", "compatibility_matrix"],
           "b7_previous_artifacts_are_rejected_before_execution", False)


def run(name, command, env, prefix="exact"):
    if "--test" in command and "20o_b7_tutorial" in command:
        env = dict(env, XIAO_B7_TUTORIAL_EVIDENCE=str(replay.WORK / "tutorials" / f"{name}-{uuid4().hex[:8]}"))
    result = original_run(name, command, env, prefix)
    if "20o_b7_tutorial" in command:
        result["tutorial_evidence_dir"] = str(Path(env["XIAO_B7_TUTORIAL_EVIDENCE"]).relative_to(replay.REPO))
    return result


def environment():
    env = {key: value for key, value in os.environ.items()
           if not key.startswith("RUST_BIGDECIMAL_") and key != "XIAO_ACTIVE_ENV"}
    vcvars = env.get("XIAO_B7_SEC_VCVARS64")
    if not vcvars:
        locator = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
        install = subprocess.check_output(
            [str(locator), "-latest", "-products", "*", "-requires",
             "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath"],
            env=env, text=True, timeout=30,
        ).strip()
        vcvars = str(Path(install) / "VC/Auxiliary/Build/vcvars64.bat")
    setup = subprocess.check_output(f'cmd.exe /d /s /c ""{vcvars}" >nul && set"', env=env, timeout=60)
    for line in setup.decode("oem", errors="replace").splitlines():
        key, separator, value = line.partition("=")
        if key and separator:
            env[key.upper()] = value
    env.update(CARGO_TERM_COLOR="never", CARGO_TARGET_DIR=str(replay.RELEASE.parent),
               XIAO_TARGET_TRIPLE=replay.RUNTIME, XIAO_STDLIB_ROOT=str(replay.REPO / "stdlib"),
               XIAO_RUNTIME_LIBRARY=str(replay.RELEASE / "xiao_runtime.lib"),
               XIAO_B7_TUTORIAL_EVIDENCE=str(replay.WORK / "tutorials"))
    for key, tool in (("XIAO_CLANG", "clang"), ("XIAO_LLVM_AS", "llvm-as"), ("XIAO_LLC", "llc")):
        env[key] = env.get(key) or shutil.which(tool, path=env["PATH"])
        if not env[key]:
            raise SystemExit(f"未找到 {tool}")
    return env


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit("用法：replay_snapshot.py <快照根目录> [--dev-kernels | --only 名称]")
    snapshot = Path(sys.argv.pop(1)).resolve()
    if snapshot == replay.REPO or not (snapshot / "core/rust/Cargo.lock").is_file():
        raise SystemExit("请传入独立的提交归档目录")
    replay.REPO = snapshot
    replay.RELEASE = snapshot / "core/rust/target/release"
    replay.WORK = snapshot / "target/b7-sec"
    replay.environment = environment
    replay.selectors = selectors
    replay.run = run
    raise SystemExit(replay.main())
