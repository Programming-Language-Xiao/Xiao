"""从 B3-6C 原件重算摘要，封存逐件验证及运行输出。"""

import argparse
import hashlib
import json
from pathlib import Path
import re
from zipfile import ZIP_DEFLATED, ZipFile


LOGS = Path(__file__).resolve().parent


def read(path):
    return json.loads(path.read_bytes())


def identity(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def save(path, data):
    with path.open("x", encoding="utf-8", newline="\n") as out:
        json.dump(data, out, ensure_ascii=False, indent=2)
        out.write("\n")


def run_root(name):
    assert read(LOGS / f"{name}.json")["exit"] == 0, name
    stdout = (LOGS / f"{name}.stdout.log").read_text(encoding="utf-8")
    assert stdout.count("test result: ok. 1 passed; 0 failed; 0 ignored;") == 1, name
    return re.search(r"^B3-6C 任务目录 (.*)$", stdout, re.MULTILINE)[1]


def check_tests(replay, native):
    for run in [replay, native]:
        assert len(list(run.glob("*/frontend.json"))) == 13, run
    for name in [case.parent.name for case in replay.glob("*/frontend.json")]:
        left = read(replay / name / "frontend.json")
        right = read(native / name / "frontend.json")
        # 入口文件各自位于隔离的任务目录中。
        for ir in [left, right]:
            for module in ir["modules"]:
                if not module["name"].startswith("stdlib.") and module["path"].endswith("main.xiao"):
                    module["path"] = "main.xiao"
        assert left == right, name
    for phase, count, status in [("vm-miss", 293, 0), ("alternate", 298, 0), ("error", 304, 3)]:
        response = read(replay / "mixed" / f"{phase}.json")
        assert len(response["events"]) == count and response["exit_code"] == status


def native_matrix(root, link_log, object_format):
    rows = []
    commands = link_log.read_text(encoding="utf-8").replace("\\\\", "/").replace("\\", "/").splitlines()
    for receipt in sorted(root.glob("*/*/verification.json")):
        directory = receipt.parent
        case = directory.parent.name
        row = read(receipt)
        binary = directory / ("carrier.exe" if object_format == "coff" else "carrier")
        llvm = directory / "carrier.ll"
        assert row["verification"] == "complete" and row["object_format"] == object_format
        assert row["declared"] == row["observed"] and not row["unclassified"]
        assert row["binary"]["sha256"] == identity(binary.read_bytes())["sha256"]
        assert row["llvm"]["sha256"] == identity(llvm.read_bytes())["sha256"]
        assert row["frontend_ir"]["sha256"] == identity((directory.parent / "frontend.json").read_bytes())["sha256"]
        assert row["source"]["sha256"] == identity((directory.parent / "main.xiao").read_bytes())["sha256"]
        if row["map"]:
            assert row["map"]["artifact_sha256"] == row["binary"]["sha256"]
            assert row["map"]["sha256"] == identity((directory / "carrier.exe.map").read_bytes())["sha256"]
        level = row["optimization"]
        tag = f"/{case}/{directory.name}/carrier"
        clang = [command for command in commands if tag in command and '"-cc1"' in command]
        linker = [command for command in commands if tag in command and "-cc1" not in command]
        assert len(clang) == len(linker) == 1, (case, level, clang, linker)
        assert f'"-O{level}"' in clang[0], clang[0]
        runtime = row["runtime"]["path"].replace("\\", "/")
        assert runtime.lower() in linker[0].lower(), (runtime, linker[0])
        exits = {item.stem: read(item)["exit"] for item in directory.glob("*.json") if item != receipt}
        assert exits["success"] == 0 and not (directory / "success.stderr").read_bytes()
        if "runtime-error" in exits:
            assert exits["runtime-error"] == 3
        rows.append({
            "case": case, "runtime_mode": directory.name.split("-")[0], "optimization": level,
            "verification": row["verification"], "binary": row["binary"]["sha256"],
            "llvm": row["llvm"]["sha256"], "map": row["map"], "exits": exits,
            "declared": row["declared"], "observed": row["observed"], "unclassified": row["unclassified"],
            "runtime": row["runtime"], "toolchain_fingerprint": row["toolchain_fingerprint"],
        })
    assert len(rows) == 28 and sum("runtime-error" in row["exits"] for row in rows) == 2
    return rows


def pack(filename, roots, extra=()):
    output = LOGS / filename
    manifest = {}
    with ZipFile(output, "x", compression=ZIP_DEFLATED, compresslevel=6) as archive:
        for prefix, root in roots:
            for path in sorted(root.rglob("*")):
                if not path.is_file():
                    continue
                relative = path.relative_to(root)
                if relative.parts[0] == "home":
                    continue
                if "archive-cache" in relative.parts and path.name != "global.pb":
                    continue
                name = f"{prefix}/{relative.as_posix()}"
                archive.write(path, name)
                manifest[name] = identity(path.read_bytes())
        for path in extra:
            archive.write(path, path.name)
            manifest[path.name] = identity(path.read_bytes())
    with ZipFile(output) as archive:
        assert archive.testzip() is None
        assert set(archive.namelist()) == set(manifest)
        for name, record in manifest.items():
            assert identity(archive.read(name)) == record
    return {"archive": identity(output.read_bytes()), "members": manifest}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("task", type=Path)
    parser.add_argument("compat", type=Path)
    args = parser.parse_args()
    win_vm = Path(run_root("carrier-c-final"))
    win_native = Path(run_root("windows-native-final"))
    linux = args.task / "linux-evidence"
    lin_vm = linux / Path(run_root("linux-carrier-final")).name
    lin_native = linux / Path(run_root("linux-native-final")).name
    version = args.compat
    check_tests(win_vm, win_native)
    check_tests(lin_vm, lin_native)

    win_clang = LOGS / "windows-native-final.clang.log"
    lin_clang = args.task / "linux-native-final.clang.log"
    native = {
        "windows": native_matrix(win_native, win_clang, "coff"),
        "linux": native_matrix(lin_native, lin_clang, "elf"),
    }
    save(LOGS / "native-products.json", native)
    for name in ("compatibility.json", "version-diff.json"):
        with (LOGS / name).open("xb") as output:
            output.write((version / name).read_bytes())

    archives = {
        "windows-native.zip": pack("windows-native.zip", [("native", win_native)], [win_clang]),
        "linux-native.zip": pack("linux-native.zip", [("native", lin_native)], [lin_clang]),
        "replays.zip": pack("replays.zip", [("windows", win_vm), ("linux", lin_vm)]),
        "compatibility.zip": pack("compatibility.zip", [("compatibility", version)]),
    }
    mixed = {
        "windows": read(win_vm / "mixed/index.json"),
        "linux": read(lin_vm / "mixed/index.json"),
    }
    assert mixed["windows"]["archive_sha256"] == mixed["linux"]["archive_sha256"]
    save(LOGS / "evidence.json", {"archives": archives, "mixed": mixed})
    for filename, receipt in archives.items():
        print(filename, len(receipt["members"]), receipt["archive"]["bytes"], receipt["archive"]["sha256"])


if __name__ == "__main__":
    main()
