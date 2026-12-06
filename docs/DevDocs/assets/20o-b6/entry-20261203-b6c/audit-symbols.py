"""核对发布静态库的 ABI 增量和单个 COFF 入口所链接的组件。"""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess


HERE = Path(__file__).resolve().parent
FREEZE = HERE.parent / "entry-20261203-b6-0/freeze.json"
FUNCTIONS = {
    row["c_symbol"]: row["coff_component"]
    for module in json.loads(FREEZE.read_text(encoding="utf-8"))["modules"]
    for row in module["functions"]
}
PARSE_BYTES = {"xiao_runtime_json_parse_bytes", "xiao_runtime_toml_parse_bytes"}
STRONG_RELEASE = "xiao_runtime_value_release_strong"
WEAK_RELEASE = "xiao_runtime_weak_release"
WINDOWS_LIBS = ["kernel32", "ntdll", "userenv", "ws2_32", "dbghelp"]


def run(output, name, command):
    """保留工具输出和退出码，错误立即中止当前对账。"""
    done = subprocess.run(command, capture_output=True, timeout=120)
    for kind, content in [("stdout", done.stdout), ("stderr", done.stderr)]:
        (output / f"{name}.{kind}.log").write_bytes(content)
    (output / f"{name}.exit").write_text(f"{done.returncode}\n", encoding="ascii")
    assert done.returncode == 0, (command, done.stderr)
    return done.stdout.decode("utf-8")


def symbols(nm, output, name, library):
    """POSIX 清单按定义且全局的 Xiao ABI 符号对账。"""
    text = run(output, name, [nm, "--defined-only", "--extern-only", "--format=posix", library])
    return set(re.findall(r"^_?(xiao_runtime_\w+)\s+\w\s", text, re.MULTILINE))


def coff(compiler, readobj, output, runtime, images):
    """单符号作为唯一 LLVM 根，检查真实 MAP，另核对产品导入和导出表。"""
    linker = [flag for lib in WINDOWS_LIBS for flag in ("-Xlinker", f"{lib}.lib")]
    for symbol in sorted(FUNCTIONS.keys() | PARSE_BYTES):
        llvm, image, link_map = (output / f"{symbol}.{suffix}" for suffix in ("ll", "exe", "map"))
        llvm.write_text(
            f"declare void @{symbol}()\ndefine i32 @main() {{\nentry:\n"
            f"  %slot = alloca ptr\n  store volatile ptr @{symbol}, ptr %slot\n  ret i32 0\n}}\n",
            encoding="ascii",
        )
        run(output, symbol, [
            compiler, "-target", "x86_64-pc-windows-msvc", "-Wno-override-module",
            llvm, runtime, *linker, "-Xlinker", "/NODEFAULTLIB:msvcrt", "-Xlinker", f"/MAP:{link_map}",
            "-Xlinker", "/INCREMENTAL:NO", "-Xlinker", "/OPT:REF", "-o", image,
        ])
        observed = set(re.findall(
            r"^\s+\w+:\w+\s+(xiao_runtime_\w+)\s",
            link_map.read_text(encoding="utf-8", errors="replace"), re.MULTILINE,
        ))
        assert {symbol, STRONG_RELEASE} <= observed, (symbol, observed)
        assert (WEAK_RELEASE in observed) == (symbol not in PARSE_BYTES), (symbol, observed)
        print(symbol, FUNCTIONS.get(symbol, "parse_bytes"), "strong=1", f"weak={int(WEAK_RELEASE in observed)}")
    for image in sorted(images.glob("*/*.exe")):
        text = run(output, f"{image.parent.name}-{image.stem}-pe", [readobj, "--coff-exports", "--coff-imports", image])
        assert "Export {" not in text, text
        libraries = re.findall(r"^  Name: (\S+\.dll)$", text, re.MULTILINE | re.IGNORECASE)
        assert libraries, image
        assert not any(re.search(r"regex|flate|zlib|miniz|adler", lib, re.I) for lib in libraries)
        print(image.parent.name, image.stem, "PE exports=0", "imports", libraries)


def main(args):
    """对账新增项，同时保存旧、新静态库清单。"""
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    nm = shutil.which("llvm-nm")
    old = symbols(nm, output, "baseline-runtime", args.baseline)
    new = symbols(nm, output, "current-runtime", args.runtime)
    assert not old - new, old - new
    assert new - old == FUNCTIONS.keys(), (new - old, FUNCTIONS.keys() - new)
    print(f"ABI exports {len(old)} -> {len(new)}, additions={len(FUNCTIONS)}")
    coff(os.environ["XIAO_CLANG"], shutil.which("llvm-readobj"), output, args.runtime, args.images)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("output", "baseline", "runtime", "images"):
        parser.add_argument(f"--{name}", type=lambda value: Path(value).resolve(), required=True)
    main(parser.parse_args())
