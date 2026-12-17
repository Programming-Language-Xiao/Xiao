#!/usr/bin/env python3
"""确定性调参扫描：Windows 上函数个数 -> input/final/ratio 与报告干净度。

对每个函数个数使用同一固定候选执行：
1. 生成 gen-expand-xiao.py 源码；
2. 实际 Bun CLI `-O0 --emit-llvm` 取得 plain IR；
3. 独立 opt（与产品相同 flags）重放并测量 input/raw/canonical/final/ratio；
4. 汇总写入 tuning.json；临时工作目录全部清理，不入库大文件。

只用于记录调参依据，不替代 probe 的实际 CLI 拒绝证据。
"""

import argparse
import importlib.util
import json
import os
import pathlib
import shutil
import sys

sys.dont_write_bytecode = True

SCRIPT_DIR = pathlib.Path(__file__).resolve().parent


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ["core", "runtime", "sdk", "manifest", "work", "out"]:
        parser.add_argument("--" + key, required=True)
    parser.add_argument("--bun", default=None)
    parser.add_argument("--functions", default="4,8,12,20,24,26")
    parser.add_argument("--timeout", type=float, default=360.0)
    args = parser.parse_args()

    probe = load_module("probe_ir_growth_win", SCRIPT_DIR / "probe-ir-growth-win.py")
    generator = load_module("gen_expand_xiao", SCRIPT_DIR / "gen-expand-xiao.py")
    repo = probe.find_repo(SCRIPT_DIR)
    functions_list = [int(x) for x in args.functions.split(",") if x.strip()]
    assert functions_list and 26 in functions_list, "sweep must include selected shape functions=26"

    work = pathlib.Path(args.work).resolve()
    repo_resolved = repo.resolve()
    if work.exists():
        if work == repo_resolved or repo_resolved in work.parents:
            raise SystemExit(f"refusing repository work dir: {work}")
        shutil.rmtree(work)
    work.mkdir(parents=True)
    (work / "home").mkdir()
    tmp_dir = work / "_tmp"
    tmp_dir.mkdir()
    receipt_dir = work / "receipts"
    receipt_dir.mkdir()

    manifest_path = pathlib.Path(args.manifest).resolve()
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    role_paths = {
        item["role"]: item["path"]
        for item in manifest["files"]
        if item["role"] in ("opt", "plugin", "clang", "llvm-as", "llc", "linker")
    }
    clang_bin = pathlib.Path(args.sdk) / "bin/clang.exe"
    env = os.environ.copy()
    env.update(
        {
            "XIAO_CORE_PATH": str(pathlib.Path(args.core).resolve()),
            "XIAO_RUNTIME_LIBRARY": str(pathlib.Path(args.runtime).resolve()),
            "XIAO_CLANG": str(clang_bin),
            "XIAO_LLVM_AS": str(pathlib.Path(args.sdk) / "bin/llvm-as.exe"),
            "XIAO_LLC": str(pathlib.Path(args.sdk) / "bin/llc.exe"),
            "XIAO_OPT": str(role_paths["opt"]),
            "XIAO_HOME": str(work / "home"),
            "NO_COLOR": "1",
        }
    )
    bun = args.bun or shutil.which("bun")
    assert bun, "bun not found; pass --bun"
    cli_prefix = [bun, str(repo / "cli" / "ts" / "src" / "main.ts")]
    tools = {"opt": role_paths["opt"], "plugin": role_paths["plugin"]}

    cases = []
    for functions in functions_list:
        case = work / f"n{functions}"
        for sub in [case, case / "plain", case / "diag"]:
            sub.mkdir(parents=True, exist_ok=True)
        source_path = case / "shape.xiao"
        generated = generator.generate(source_path, functions)
        plain_exe = case / "plain/plain.exe"
        plain_ir = case / "plain/plain.ll"
        plain_build = probe.run_cli(
            f"n{functions}-plain",
            cli_prefix
            + [
                "build",
                str(source_path),
                "-o",
                str(plain_exe),
                "-O0",
                "--emit-llvm",
                str(plain_ir),
                "--json",
            ],
            case / "plain",
            env,
            receipt_dir,
            tmp_dir,
            args.timeout,
        )
        assert plain_build["exit"] == 0 and plain_ir.is_file(), plain_build
        ir_analysis = probe.compute_obf_input_sizes(plain_ir)
        diag = probe.run_independent_opt(
            None,
            f"n{functions}-diag",
            plain_ir,
            case / "diag",
            receipt_dir,
            tmp_dir,
            args.timeout,
            tools,
            target_size=False,
        )
        report = diag.get("report") or {}
        cases.append(
            {
                "functions": functions,
                "source_bytes": generated["bytes"],
                "source_sha256": generated["sha256"],
                "plain_ir_bytes": ir_analysis["plain_ir_text_bytes"],
                "input_bytes": diag["input"]["bytes"],
                "startup_bytes": diag["startup"]["bytes"],
                "optimized_bytes": diag["optimized"]["bytes"],
                "raw_bytes": diag["raw_obfuscated"]["bytes"],
                "raw_crlf": diag["raw_obfuscated"]["crlf_count"],
                "canonical_bytes": diag["canonical_obfuscated"]["bytes"],
                "final_bytes": diag["final_ir"]["bytes"],
                "ratio": diag["final_ir"]["growth_ratio"],
                "over_128x": diag["final_ir"]["over_128x"],
                "raw_le_64mib": diag["raw_obfuscated"]["bytes"] <= probe.IR_BYTES,
                "canonical_le_64mib": diag["canonical_obfuscated"]["bytes"] <= probe.IR_BYTES,
                "final_le_64mib": diag["final_ir"]["bytes"] <= probe.IR_BYTES,
                "report_clean": report.get("clean_for_product"),
                "functions_total": report.get("functions_total"),
                "required_functions_total": report.get("required_functions_total"),
                "budget_limited_count": report.get("budget_limited_count"),
                "skipped_count": report.get("skipped_count"),
                "passes": {
                    pid: {
                        "transformed_count": item.get("transformed_count"),
                        "transformations_total": item.get("transformations_total"),
                    }
                    for pid, item in (report.get("passes") or {}).items()
                },
                "diag_passed": diag["passed"],
                "failed_assertions": diag["failed_assertions"],
            }
        )
        print(
            f"[sweep] n={functions} input={diag['input']['bytes']} final={diag['final_ir']['bytes']} "
            f"ratio={diag['final_ir']['growth_ratio']} clean={report.get('clean_for_product')}",
            flush=True,
        )

    removed_files = 0
    bytes_removed = 0
    for path in sorted(work.rglob("*")):
        if path.is_file() and not path.is_symlink():
            removed_files += 1
            bytes_removed += path.stat().st_size
    shutil.rmtree(work)

    selected = next(c for c in cases if c["functions"] == 26)
    tuning = {
        "schema": "23c-ir-growth-win-tuning-v1",
        "generator": {
            "script": "gen-expand-xiao.py",
            "script_sha256": probe.file_info(SCRIPT_DIR / "gen-expand-xiao.py")["sha256"],
            "shape": "expand{i}(int x): if x > i return x; return 0, plus small xiao_entry for-loop; unused functions still compiled/obfuscated",
        },
        "method": "actual CLI plain --emit-llvm + independent opt replay with exact product flags (diagnostic only)",
        "selected_functions": 26,
        "selected_case": selected,
        "cases": cases,
        "temp_work": {
            "path": str(work),
            "removed_files": removed_files,
            "bytes_removed": bytes_removed,
            "removed": not work.exists(),
        },
    }
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(tuning, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"[sweep] removed {removed_files} files / {bytes_removed} bytes; wrote {out}", flush=True)


if __name__ == "__main__":
    main()
