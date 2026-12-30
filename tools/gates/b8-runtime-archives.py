"""从同一次锁定发布构建制作核心与可选组件归档。"""

import argparse
from collections import Counter, defaultdict
from hashlib import sha256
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


def archive_names(target, component="http"):
    """返回目标平台的两个归档文件名。"""
    if target.endswith("msvc"):
        return "xiao_runtime.lib", f"xiao_runtime_{component}.lib"
    return "libxiao_runtime.a", f"libxiao_runtime_{component}.a"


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


COMPONENTS = {
    "http": ("xiao_runtime_http_", 19),
    "sqlite": ("xiao_runtime_db_sqlite_", 31),
    "postgres": ("xiao_runtime_db_postgres_", 32),
    "redis": ("xiao_runtime_redis_", 10),
    "mysql": ("xiao_runtime_mysql_", 34),
}
WEBSOCKET_V1_SYMBOLS = Counter(
    f"xiao_runtime_http_websocket_v1_{name}"
    for name in ("connect", "send_text", "send_binary", "ping", "receive", "close")
)


def archive_objects(path, names):
    """Read named member payloads, supporting GNU/COFF and BSD name tables."""
    with path.open("rb") as archive:
        if archive.read(8) != b"!<arch>\n":
            raise ValueError(f"无效的静态归档 {path}")
        names_table = b""
        while header := archive.read(60):
            if len(header) != 60 or header[58:] != b"`\n":
                raise ValueError(f"无效的归档成员头 {path}")
            size = int(header[48:58])
            start = archive.tell()
            name = header[:16].rstrip()
            if name == b"//":
                names_table = archive.read(size)
                name = b""
            elif name.startswith(b"#1/"):
                name_size = int(name[3:])
                name = archive.read(name_size).rstrip(b"\0")
            elif name.startswith(b"/") and name[1:].isdigit():
                name = re.split(rb"/\n|\0", names_table[int(name[1:]):], maxsplit=1)[0]
            else:
                name = name.rstrip(b"/")
            decoded = name.decode("utf-8")
            if decoded in names:
                payload_size = start + size - archive.tell()
                payload = archive.read(payload_size)
                if len(payload) != payload_size:
                    raise ValueError(f"归档成员被截断 {decoded}")
                yield decoded, payload
            archive.seek(start + size + size % 2)


def member_digests(path, names):
    digests = defaultdict(Counter)
    for name, payload in archive_objects(path, names):
        digests[name][sha256(payload).digest()] += 1
    if digests.keys() != names:
        raise ValueError(f"无法读取 {path} 的共享成员")
    return digests


def distribute_objects(target, core, core_members, bundles, bundle_members, scratch):
    """Keep ordinary shared files identical and compare COFF imports by payload."""
    owners = defaultdict(list)
    for component, members in bundle_members.items():
        for name in members:
            owners[name].append(component)
    overlapping = {
        name for name, components in owners.items() if name in core_members or len(components) > 1
    }
    core_names = overlapping & core_members.keys()
    digests = {"core": member_digests(core, core_names)}
    for component, bundle in bundles.items():
        names = overlapping & bundle_members[component].keys()
        if not names & core_names:
            raise ValueError(f"{component} 与核心 Runtime 没有共享对象")
        digests[component] = member_digests(bundle, names)
    destinations = {}
    for name in overlapping:
        source_names = (["core"] if name in core_names else []) + owners[name]
        entries = [digests[source][name] for source in source_names]
        # COFF import libraries store different symbol records under the DLL name.
        if not (target.endswith("msvc") and name.lower().endswith(".dll")):
            if any(entry != entries[0] for entry in entries[1:]):
                raise ValueError(f"共享成员内容不匹配 {name}")
        for digest in set().union(*entries) - digests["core"].get(name, {}).keys():
            sources = [source for source in owners[name] if digest in digests[source][name]]
            destinations[(name, digest)] = sources[0] if len(sources) == 1 else "shared"

    objects = defaultdict(list)
    for component, bundle in bundles.items():
        for name, payload in archive_objects(bundle, overlapping & bundle_members[component].keys()):
            destination = destinations.pop((name, sha256(payload).digest()), None)
            if destination is None:
                continue
            if Path(name).name != name or name in {".", ".."}:
                raise ValueError(f"不支持的归档成员路径 {name}")
            member_dir = scratch / destination / str(len(objects[destination]))
            member_dir.mkdir(parents=True)
            path = member_dir / name
            path.write_bytes(payload)
            objects[destination].append(path)
    if destinations:
        raise ValueError("未读取到全部共享成员")
    return overlapping, objects


def append_members(ar, archive, members, scratch):
    if members:
        response = scratch / "append-members.rsp"
        response.write_text("".join(f'"{path}"\n' for path in members), encoding="utf-8")
        subprocess.run([ar, "qcs", archive, "@" + str(response)], check=True, timeout=60)


def verify_core_abi(nm, core):
    core_symbols = abi_symbols(nm, core)
    if any(count != 1 for count in core_symbols.values()):
        raise ValueError("核心 Runtime 有重复的 C ABI")
    prefixes = [prefix for prefix, _ in COMPONENTS.values()] + ["ares_", "sqlite3_"]
    references = subprocess.check_output(
        [nm, "--extern-only", "--format=posix", core], timeout=60
    )
    optional = "|".join(prefixes).encode("ascii")
    if re.search(rb"(?m)^_?(?:" + optional + rb")\w+ [A-Za-z] ", references):
        raise ValueError("核心 Runtime 含有可选组件符号")
    return core_symbols


def verify_component_abi(nm, library, component, declarations, seen):
    rows = [row for row in declarations if row["kind"] == component]
    declared = Counter(row["abi_symbol"] for row in rows)
    expected = declared
    receipt = {f"core_{component}_symbols": 0}
    if component == "http":
        expected = Counter(row["abi_symbol"] for row in rows if row["module"] == "stdlib.http")
        extension = Counter(row["abi_symbol"] for row in rows if row["module"] == "stdlib.websocket")
        if extension != WEBSOCKET_V1_SYMBOLS or declared != expected + extension:
            raise ValueError("WebSocket v1 扩展符号不完整")
        receipt["websocket_v1_abi"] = sorted(extension)
    symbols = abi_symbols(nm, library)
    if (len(expected) != COMPONENTS[component][1] or symbols != declared or seen & symbols
            or any(count != 1 for count in declared.values())):
        raise ValueError(f"{component} 归档的 ABI 归属或定义次数有误")
    seen.update(symbols)
    receipt[f"{component}_abi"] = sorted(expected)
    return receipt


def verify_abi(nm, core, http):
    """复查 B8 发布或夹具归档中的符号及归属。"""
    declarations = json.loads(REGISTRY.read_text(encoding="utf-8"))["intrinsics"]
    core_symbols = verify_core_abi(nm, core)
    return {
        "core_abi_count": len(core_symbols),
        "duplicate_abi_symbols": 0,
        **verify_component_abi(nm, http, "http", declarations, core_symbols),
    }


def verify_and_split(ar, nm, target, core, bundles, directory, scratch):
    """Compare shared objects before moving them into a single archive."""
    declarations = json.loads(REGISTRY.read_text(encoding="utf-8"))["intrinsics"]
    core_symbols = verify_core_abi(nm, core)

    core_members = archive_members(ar, core)
    bundle_members = {component: archive_members(ar, path) for component, path in bundles.items()}
    overlapping, relocated = distribute_objects(target, core, core_members, bundles, bundle_members, scratch)
    receipt = {"core_members": core_members.total(), "core_abi_count": len(core_symbols)}
    seen = core_symbols.copy()
    for component, bundle in bundles.items():
        members = bundle_members[component]
        allocator = [name for name in members
                     if re.fullmatch(rf"xiao_runtime_{component}[^.]*\.[a-z0-9]+\.rcgu\.o", name)]
        if len(allocator) != 1:
            raise ValueError(f"无法定位 {component} staticlib 的 Rust 分配器对象")
        removal = Counter({name: members[name] for name in (*(overlapping & members.keys()), *allocator)})
        response = scratch / "archive-members.rsp"
        response.write_text("".join(f'"{name}"\n' for name in sorted(removal.elements())), encoding="utf-8")
        _, filename = archive_names(target, component)
        library = scratch / filename
        shutil.copyfile(bundle, library)
        subprocess.run([ar, "dP", library, "@" + str(response)], check=True, timeout=60)
        append_members(ar, library, relocated[component], scratch)
        actual = archive_members(ar, library)
        if actual != members - removal + Counter(path.name for path in relocated[component]):
            raise ValueError(f"{component} 组件归档的成员有误")
        receipt.update(verify_component_abi(nm, library, component, declarations, seen))
        (directory / component).mkdir()
        library.replace(directory / component / filename)
        receipt.update({
            component: common.identity(directory / component / filename),
            f"cargo_{component}": common.identity(bundle),
            f"{component}_members": actual.total(),
        })
    if shared_objects := relocated["shared"]:
        _, filename = archive_names(target, "components")
        combined = directory / filename
        append_members(ar, combined, shared_objects, scratch)
        if archive_members(ar, combined) != Counter(path.name for path in shared_objects) or abi_symbols(nm, combined):
            raise ValueError("共享组件归档的成员或符号有误")
        receipt["shared"] = common.identity(combined)
        receipt["shared_members"] = len(shared_objects)
    receipt["duplicate_abi_symbols"] = 0
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=common.TARGETS, required=True)
    parser.add_argument("--target-dir", type=Path)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--fixture", action="store_true")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--component", choices=(*COMPONENTS, "all"), default="http")
    args = parser.parse_args()
    if args.fixture and args.component != "http":
        parser.error("--fixture 仅用于 HTTP 夹具")
    components = list(COMPONENTS) if args.component == "all" else [args.component]
    features = {component: [] for component in components}
    core_features = ["tls-test-support"] if args.fixture else []
    if args.fixture:
        features["http"] = ["b8-evidence"]
    if "sqlite" in features:
        features["sqlite"] = ["db-sqlite"]
    directory = args.output_dir.resolve()
    directory.mkdir(parents=True)
    ar, nm = (str(Path(os.environ[key]).resolve(strict=True))
              for key in ("XIAO_LLVM_AR", "XIAO_LLVM_NM"))
    rustc = subprocess.check_output(["rustc", f"+{common.RUST}", "-vV"], text=True)
    if f"host: {args.target}" not in rustc.splitlines():
        raise ValueError("rustc 宿主与 Runtime 归档目标不符")
    target_dir = args.target_dir or common.REPO / (
        "core/rust/target/b8-fixture" if args.fixture else "core/rust/target"
    )
    command = ["cargo", f"+{common.RUST}", "build", "--locked",
               "--manifest-path", common.MANIFEST, "--release", "-p", "xiao-runtime",
               "--target-dir", target_dir.resolve(), "--message-format=json-render-diagnostics"]
    if args.offline:
        command.append("--offline")
    for component, flags in features.items():
        command.extend(["-p", f"xiao-runtime-{component}"])
        for flag in flags:
            command.extend(["--features", f"xiao-runtime-{component}/{flag}"])
    build_log = directory / "cargo.stdout.log"
    with build_log.open("wb") as stdout, (directory / "cargo.stderr.log").open("wb") as stderr:
        subprocess.run(command, cwd=common.REPO, stdout=stdout, stderr=stderr, check=True, timeout=1800)
    events = [json.loads(line) for line in build_log.read_bytes().splitlines()]
    core_name, _ = archive_names(args.target)
    core = artifact(events, "xiao_runtime", core_name, core_features)
    bundles = {
        name: artifact(events, f"xiao_runtime_{name}", archive_names(args.target, name)[1], features[name])
        for name in components
    }
    with tempfile.TemporaryDirectory(dir=directory) as temporary:
        receipt = verify_and_split(ar, nm, args.target, core, bundles, directory, Path(temporary))
        shutil.copyfile(core, directory / core_name)
    common.write_json(directory / "archives.json", {
        "target": args.target, "features": next(iter(features.values())) if len(components) == 1 else features,
        "core_features": core_features,
        "core": common.identity(directory / core_name),
        "cargo": common.identity(build_log),
        **receipt,
    })
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
