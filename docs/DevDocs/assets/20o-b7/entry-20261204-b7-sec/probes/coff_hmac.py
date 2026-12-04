"""提取 Windows 发布库中 HMAC 验证及比较函数的 COFF 反汇编。"""

from pathlib import Path
import re
import subprocess
import sys

from replay import LOGS


def main():
    snapshot = Path(sys.argv[1]).resolve()
    library = snapshot / "core/rust/target/release/xiao_runtime.lib"
    work = snapshot / "target/b7-sec/hmac-coff"
    work.mkdir(exist_ok=True, parents=True)
    nm = subprocess.run(["llvm-nm", "-A", "--defined-only", library], capture_output=True, check=True)
    (LOGS / "hmac-coff.stderr.log").write_bytes(nm.stderr)
    symbol_lines = [line for line in nm.stdout.decode().splitlines() if re.search(
        r"\b[ tT] (_ZN54_.*ConstantTimeEq.*5ct_eq\S+|_ZN12xiao_runtime4hmac19verify_with_backend\S+)$", line)]
    assert len(symbol_lines) == 2
    member, = {line.rsplit(":", 2)[1] for line in symbol_lines}
    subprocess.run(["llvm-ar", "x", library, member], cwd=work, check=True)
    objdump = subprocess.run(["llvm-objdump", "-dr", member], cwd=work, capture_output=True, check=True)
    (LOGS / "hmac-objdump.stderr.log").write_bytes(objdump.stderr)
    text = objdump.stdout.decode()
    for line in symbol_lines:
        symbol = line.split()[-1]
        label = "comparison" if "5ct_eq" in symbol else "call-site"
        function = re.search(rf"(?m)^\w+ <{re.escape(symbol)}>:\n(?:[^\n]+\n)+", text)
        assert function is not None
        (LOGS / f"hmac-{label}-disassembly.log").write_text(function[0], encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
