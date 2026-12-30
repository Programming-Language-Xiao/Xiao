"""从同一次锁定发布构建制作核心与 HTTP 组件归档。"""

import argparse
from collections import Counter
from importlib import import_module
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

common = import_module("b4-tutorials")
REGISTRY = common.REPO / "core/rust/crates/xiao-intrinsics/intrinsics.json"


def archive_names(target):
    """返回目标平台的两个归档文件名。"""
    if target.endswith("msvc"):
        return "xiao_runtime.lib", "xiao_runtime_http.lib"
    return "libxiao_runtime.a", "libxiao_runtime_http.a"


def artifact(events, package, filename, features):
    """取得同一发布构建记录中的准确归档路径。"""
    return next(
        Path(path).resolve(strict=True)
        for event in events
        if event["reason"] == "compiler-artifact"
        and event["target"]["name"] == package
        and "staticlib" in event["target"]["crate_types"]
        and event["features"] == features
        and event["profile"]["opt_level"] == "3"
        and not event["profile"]["debug_assertions"]
        and not event["profile"]["test"]
        for path in event["filenames"]
        if Path(path).name == filename
    )


def archive_members(ar, path):
    """保留同名 COFF 导入成员的计数。"""
    return Counter(subprocess.check_output([ar, "t", path], text=True, timeout=60).splitlines())


def abi_symbols(nm, path):
    """读取 CPU 对象的已定义 Xiao C 符号，统一 Mach-O 下划线。"""
    listing = subprocess.check_output(
        [nm, "--defined-only", "--extern-only", "--format=posix", path], timeout=60
    )
    return Counter(
        symbol.decode("ascii")
        for symbol in re.findall(rb"(?m)^_?(xiao_runtime_\w+) [Tt] ", listing)
    )


def verify_abi(nm, core, http):
    """核对 ABI 归属及归档内外的重复定义。"""
    declarations = json.loads(REGISTRY.read_text(encoding="utf-8"))["intrinsics"]
    component = [row for row in declarations if row["kind"] == "http"]
    expected = Counter(row["abi_symbol"] for row in component if row["module"] == "stdlib.http")
    extension = Counter(row["abi_symbol"] for row in component if row["module"] == "stdlib.websocket")
    methods = ("connect", "send_text", "send_binary", "ping", "receive", "close")
    if (len(component) != 19 + len(methods)
            or extension != Counter(f"xiao_runtime_http_websocket_v1_{name}" for name in methods)):
        raise ValueError("WebSocket v1 扩展符号不完整")
    core_symbols = abi_symbols(nm, core)
    http_symbols = abi_symbols(nm, http)
    if (len(expected) != 19 or http_symbols != expected + extension or core_symbols & http_symbols
            or any(symbol.startswith("xiao_runtime_http_") for symbol in core_symbols)
            or any(count != 1 for count in core_symbols.values())):
        raise ValueError("Runtime 归档的 ABI 归属或定义次数有误")
    references = subprocess.check_output(
        [nm, "--extern-only", "--format=posix", core], timeout=60
    )
    if re.search(rb"(?m)^_?(xiao_runtime_http_|ares_)\w+ [A-Za-z] ", references):
        raise ValueError("核心 Runtime 含有 HTTP 或 c-ares 符号")
    return {"core_abi_count": len(core_symbols), "http_abi": sorted(expected),
            "websocket_v1_abi": sorted(extension),
            "core_http_symbols": 0, "duplicate_abi_symbols": 0}


def split_archive(ar, core, bundle, destination, scratch):
    """保留 HTTP crate 及其专属依赖，核心库提供共享对象和 Rust 分配器。"""
    core_members = archive_members(ar, core)
    bundle_members = archive_members(ar, bundle)
    shared = core_members.keys() & bundle_members.keys()
    if not shared or any(core_members[name] != bundle_members[name] for name in shared):
        raise ValueError("Runtime 归档的共享对象不匹配")
    allocator = [name for name in bundle_members
                 if re.fullmatch(r"xiao_runtime_http[^.]*\.[a-z0-9]+\.rcgu\.o", name)]
    if len(allocator) != 1:
        raise ValueError("无法定位 rustc 为 HTTP staticlib 生成的分配器对象")
    removed = Counter({name: bundle_members[name] for name in (*shared, *allocator)})
    response = scratch / "archive-members.rsp"
    response.write_text("".join(f'"{name}"\n' for name in sorted(removed.elements())), encoding="utf-8")
    shutil.copyfile(bundle, destination)
    subprocess.run([ar, "dP", destination, "@" + str(response)], check=True, timeout=60)
    members = archive_members(ar, destination)
    if members != bundle_members - removed or core_members & members:
        raise ValueError("HTTP 组件归档的成员有误")
    return {"core_members": core_members.total(), "http_members": members.total()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=common.TARGETS, required=True)
    parser.add_argument("--target-dir", type=Path)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--fixture", action="store_true")
    args = parser.parse_args()
    directory = args.output_dir.resolve()
    directory.mkdir(parents=True)
    ar, nm = (str(Path(os.environ[key]).resolve(strict=True))
              for key in ("XIAO_LLVM_AR", "XIAO_LLVM_NM"))
    rustc = subprocess.check_output(["rustc", f"+{common.RUST}", "-vV"], text=True)
    if f"host: {args.target}" not in rustc.splitlines():
        raise ValueError("rustc 宿主与 Runtime 归档目标不符")
    features = ["b8-evidence"] if args.fixture else []
    core_features = ["tls-test-support"] if args.fixture else []
    target_dir = args.target_dir or common.REPO / (
        "core/rust/target/b8-fixture" if args.fixture else "core/rust/target"
    )
    command = ["cargo", f"+{common.RUST}", "build", "--locked",
               "--manifest-path", common.MANIFEST, "--release", "-p", "xiao-runtime",
               "-p", "xiao-runtime-http", "--target-dir", target_dir.resolve(),
               "--message-format=json-render-diagnostics"]
    if args.fixture:
        command += ["--features", "xiao-runtime-http/b8-evidence"]
    build_log = directory / "cargo.stdout.log"
    with build_log.open("wb") as stdout, (directory / "cargo.stderr.log").open("wb") as stderr:
        subprocess.run(command, cwd=common.REPO, stdout=stdout, stderr=stderr, check=True, timeout=1800)
    events = [json.loads(line) for line in build_log.read_bytes().splitlines()]
    core_name, http_name = archive_names(args.target)
    core = artifact(events, "xiao_runtime", core_name, core_features)
    bundle = artifact(events, "xiao_runtime_http", http_name, features)
    with tempfile.TemporaryDirectory(dir=directory) as temporary:
        scratch = Path(temporary)
        http = scratch / http_name
        counts = split_archive(ar, core, bundle, http, scratch)
        symbols = verify_abi(nm, core, http)
        shutil.copyfile(core, scratch / core_name)
        (directory / "http").mkdir()
        http.replace(directory / "http" / http_name)
        (scratch / core_name).replace(directory / core_name)
    common.write_json(directory / "archives.json", {
        "target": args.target, "features": features, "core_features": core_features,
        "core": common.identity(directory / core_name),
        "http": common.identity(directory / "http" / http_name),
        "cargo": common.identity(build_log), "cargo_http": common.identity(bundle),
        **counts, **symbols,
    })
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
