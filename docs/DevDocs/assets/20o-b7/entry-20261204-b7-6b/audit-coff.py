"""核对 B7 发布库新增符号和 Windows 单入口 COFF 释放依赖。"""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
FREEZE = HERE.parent / "entry-20261204-b7-0" / "freeze.json"
CRYPTO = {
    fn["abi_symbol"]
    for module in json.loads(FREEZE.read_text(encoding="utf-8"))["modules"]
    for fn in module["functions"]
}
PARSE_BYTES = {"xiao_runtime_json_parse_bytes", "xiao_runtime_toml_parse_bytes"}
B6 = "xiao_runtime_regex_compile"
STRONG = "xiao_runtime_value_release_strong"
WEAK = "xiao_runtime_weak_release"
SYSTEM = ("kernel32", "ntdll", "userenv", "ws2_32", "dbghelp", "bcrypt", "advapi32")


def run(directory, name, command):
    """保存每次工具调用的命令、输出和状态。"""
    result = subprocess.run(command, capture_output=True, check=False, timeout=120)
    (directory / f"{name}.stdout.log").write_bytes(result.stdout)
    (directory / f"{name}.stderr.log").write_bytes(result.stderr)
    (directory / f"{name}.exit").write_text(f"{result.returncode}\n", encoding="ascii")
    (directory / f"{name}.command.json").write_text(
        json.dumps([os.fspath(arg) for arg in command]) + "\n", encoding="utf-8")
    assert result.returncode == 0, (command, result.stderr)
    return result.stdout.decode("utf-8")


def exported(text):
    """仅统计静态库中定义的 Xiao ABI 符号。"""
    return set(re.findall(r"^_?(xiao_runtime_\w+)\s+\w\s", text, re.MULTILINE))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runtime", type=Path, required=True)
    parser.add_argument("--previous-nm", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    runtime = args.runtime.resolve()
    previous = exported(args.previous_nm.read_text(encoding="utf-8"))
    current = exported(run(output, "runtime", [
        "llvm-nm", "--defined-only", "--extern-only", "--format=posix", runtime,
    ]))
    assert not previous - current, previous - current
    assert current - previous == CRYPTO, (current - previous, CRYPTO)
    print(f"ABI exports={len(previous)}->{len(current)} additions={len(CRYPTO)}")
    libraries = [arg for name in SYSTEM for arg in ("-Xlinker", f"{name}.lib")]
    for symbol in sorted(CRYPTO | PARSE_BYTES | {B6}):
        llvm, executable, link_map = (output / f"{symbol}.{suffix}" for suffix in ("ll", "exe", "map"))
        llvm.write_text(
            f"declare void @{symbol}()\ndefine i32 @main() {{\nentry:\n"
            f"  %slot = alloca ptr\n  store volatile ptr @{symbol}, ptr %slot\n  ret i32 0\n}}\n",
            encoding="ascii",
        )
        run(output, symbol, [
            os.environ["XIAO_CLANG"], "-target", "x86_64-pc-windows-msvc",
            "-Wno-override-module", llvm, runtime, *libraries,
            "-Xlinker", "/NODEFAULTLIB:msvcrt",
            "-Xlinker", f"/MAP:{link_map}", "-Xlinker", "/OPT:REF",
            "-Xlinker", "/INCREMENTAL:NO", "-o", executable,
        ])
        observed = set(re.findall(
            r"^\s+\w+:\w+\s+(xiao_runtime_\w+)\s",
            link_map.read_text(encoding="utf-8", errors="replace"), re.MULTILINE,
        ))
        assert {symbol, STRONG} <= observed, (symbol, observed)
        assert (WEAK in observed) == (symbol == B6), (symbol, observed)
        assert (observed & CRYPTO) == ({symbol} if symbol in CRYPTO else set()), (symbol, observed)
        print(f"{symbol} strong=1 weak={int(WEAK in observed)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
