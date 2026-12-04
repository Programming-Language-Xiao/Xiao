"""在受支持宿主执行五份 B7 教程的 VM/原生精确入口。"""

import argparse
from importlib import import_module
import os
from pathlib import Path
import shutil
import subprocess

tutorials = import_module("b4-tutorials")
REPO = tutorials.REPO
FREEZE = "docs/DevDocs/assets/20o-b7/entry-20261204-b7-0"
MODULES = ("hash", "hmac", "csprng", "aead", "tls")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=tutorials.TARGETS, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--runtime-build-log", type=Path, required=True)
    args = parser.parse_args()
    root = args.output_dir.resolve()
    root.mkdir(parents=True, exist_ok=True)
    env = {key: value for key, value in os.environ.items()
           if not key.startswith("RUST_BIGDECIMAL_") and key != "XIAO_ACTIVE_ENV"}
    env.update(CARGO_TERM_COLOR="never", XIAO_TARGET_TRIPLE=args.target,
               XIAO_STDLIB_ROOT=str(REPO / "stdlib"))
    rustc = subprocess.check_output(["rustc", f"+{tutorials.RUST}", "-vV"],
                                    cwd=REPO, env=env, text=True)
    host = next(line.removeprefix("host: ") for line in rustc.splitlines()
                if line.startswith("host: "))
    host_error = None if host == args.target else f"rustc host={host}"
    native_error, controlled = host_error, {}
    if not host_error:
        try:
            controlled = tutorials.controlled_native(env, args.runtime_build_log.resolve())
            shutil.copyfile(args.runtime_build_log, root / "runtime-build.jsonl")
        except (KeyError, OSError, ValueError) as error:
            native_error = f"原生前置条件缺失：{error}"

    files = [
        "core/rust/Cargo.lock", "tests/benchmarks/Cargo.lock",
        "core/rust/crates/xiao-intrinsics/intrinsics.json",
        "core/rust/crates/xiao-driver/tests/20o_b7_tutorial.rs",
        "tools/gates/b7-tutorials.py", f"{FREEZE}/freeze.json", f"{FREEZE}/tutorials.json",
    ]
    for module in MODULES:
        files.extend((f"stdlib/{module}.xiao", f"{FREEZE}/tutorials/{module}.md",
                      f"docs/UseDocs/library/{module}.md"))
    tutorials.write_json(root / "identity.json", {
        "target": args.target, "host": host, "rustc": rustc, "controlled": controlled,
        "files": {name: tutorials.identity(REPO / name) for name in files},
        "ci": {key: env[key] for key in ("GITHUB_SHA", "GITHUB_WORKFLOW_SHA", "GITHUB_RUN_ID",
               "GITHUB_RUN_ATTEMPT", "GITHUB_JOB", "RUNNER_OS", "RUNNER_ARCH") if key in env},
    })
    entries = {}
    for module in MODULES:
        for backend, blocked in (("vm", host_error), ("native", native_error)):
            key = f"{module}-{backend}"
            entry = tutorials.run_entry(
                root / key, module, backend, env, blocked, test_name=f"b7b_{module}_tutorial_{backend}",
                test_target="20o_b7_tutorial", evidence_env="XIAO_B7_TUTORIAL_EVIDENCE",
            )
            entries[key] = entry["state"]
    tutorials.write_json(root / "tutorials.json", entries)
    return int(any(state != "passed" for state in entries.values()))


if __name__ == "__main__":
    raise SystemExit(main())
