"""从 Windows 载体构建的 Clang 追踪和产品回执复核逐件链接命令。"""

import argparse
from collections import defaultdict
from hashlib import sha256
from importlib import import_module
import json
from pathlib import Path, PurePosixPath
import re


carrier = import_module("b3-carrier-audit")
tutorials = import_module("b3-tutorials")
MATRIX = {f"{case}/{mode}-o{opt}": opt for case, mode, opt in carrier.NATIVE_MATRIX}
TARGET = "x86_64-pc-windows-msvc"
TRACE = "clang.log"
INDEX = "carrier-links.json"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def normalized(path):
    return tutorials.normalized_trace(path).removeprefix("/?/")


def seal(raw):
    return {"bytes": len(raw), "sha256": sha256(raw).hexdigest()}


def products(members, read):
    rows = {}
    for name in sorted(members):
        path = PurePosixPath(name)
        if path.name != "verification.json":
            continue
        case = "/".join(path.parts[-3:-1])
        raw = read(name)
        row = json.loads(raw)
        require(case in MATRIX and case not in rows and row["optimization"] == MATRIX[case],
                f"载体样例或档位不符 {name}")
        require(row["target"] == TARGET and row["object_format"] == "coff"
                and row["verification"] == "complete" and row["declared"] == row["observed"]
                and row["unclassified"] == [], f"COFF 产品验证未通过 {name}")
        pe, llvm, coff_map = row["binary"], row["llvm"], row["map"]
        require(coff_map and normalized(coff_map["path"]) == normalized(pe["path"]) + ".map"
                and coff_map["artifact_sha256"] == pe["sha256"], f"PE/map 回执未绑定 {name}")
        for item, filename in ((pe, "carrier.exe"), (llvm, "carrier.ll"), (coff_map, "carrier.exe.map")):
            require(normalized(item["path"]).endswith(f"/{case}/{filename}")
                    and seal(read(str(path.parent / filename)))["sha256"] == item["sha256"],
                    f"原件路径或摘要不符 {name}/{filename}")
        rows[case] = {
            "verification_member": name, "verification_sha256": seal(raw)["sha256"],
            "verification": row["verification"], "target": row["target"],
            "optimization": row["optimization"], "capabilities": row["capabilities"],
            "binary": pe, "llvm": llvm, "map": coff_map, "runtime": row["runtime"],
        }
    require(rows.keys() == MATRIX.keys(), "COFF O0/O3 载体矩阵缺项")
    return rows


def link_index(rows, raw):
    links = defaultdict(list)
    used_maps = set()
    for number, line in enumerate(raw.decode("utf-8").splitlines(), 1):
        args = re.findall(r'"([^"]*)"', line)
        if not args or normalized(args[0]).rsplit("/", 1)[-1] not in ("link.exe", "lld-link.exe"):
            continue
        out = [arg[5:] for arg in args[1:] if arg[:5].lower() in ("-out:", "/out:")]
        maps = [arg[5:] for arg in args[1:] if arg[:5].lower() in ("-map:", "/map:")]
        require(len(out) == len(maps) == 1, f"链接命令缺少唯一的输出或 map（第 {number} 行）")
        link_map = normalized(maps[0])
        require(link_map not in used_maps and re.search(r"/xiao-coff-link-[^/]+\.map$", link_map),
                f"同次链接的临时 map 不符（第 {number} 行）")
        used_maps.add(link_map)
        links[normalized(out[0])].append((number, line, maps[0], set(map(normalized, args[1:]))))

    require(set(links) == {normalized(row["binary"]["path"]) for row in rows.values()},
            "链接命令与载体 PE 矩阵不符")
    result = {}
    for case, row in sorted(rows.items()):
        matches = links[normalized(row["binary"]["path"])]
        require(len(matches) == 1, f"载体链接命令重复 {case}")
        number, line, link_map, args = matches[0]
        require(normalized(row["runtime"]["path"]) in args, f"链接 Runtime 路径不符 {case}")
        result[case] = row | {"trace_line": number, "link_command": line, "linker_map_argument": link_map}
    return {"target": TARGET, "trace": {"path": TRACE, **seal(raw)}, "complete": len(result), "products": result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    root = parser.parse_args().root
    try:
        rows = products((p.relative_to(root).as_posix() for p in root.rglob("verification.json")),
                        lambda name: (root / name).read_bytes())
        for path, expected in {(row["runtime"]["path"], row["runtime"]["sha256"]) for row in rows.values()}:
            require(tutorials.identity(Path(path))["sha256"] == expected, f"链接 Runtime 摘要不符 {path}")
        result = link_index(rows, (root / TRACE).read_bytes())
        with (root / INDEX).open("x", encoding="utf-8", newline="\n") as file:
            json.dump(result, file, ensure_ascii=False, indent=2)
            file.write("\n")
    except (KeyError, OSError, ValueError) as error:
        parser.exit(1, f"Windows 载体链接审计失败：{error}\n")
    print(f"Windows COFF Complete 与逐件链接命令：{result['complete']}/{len(MATRIX)}")


if __name__ == "__main__":
    main()
