"""封存 B4C 原件，校验原生、工具及 ZIP 内逐件摘要。"""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import struct
from zipfile import ZIP_DEFLATED, ZipFile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def coff_metadata(data):
    pe, = struct.unpack_from("<I", data, 0x3C)
    assert data[pe:pe + 4] == b"PE\0\0"
    sections, = struct.unpack_from("<H", data, pe + 6)
    optional_size, = struct.unpack_from("<H", data, pe + 20)
    start = pe + 24 + optional_size
    for header in range(start, start + 40 * sections, 40):
        if data[header:header + 8] == b".xiaomta":
            size, _, raw_size, offset = struct.unpack_from("<IIII", data, header + 8)
            metadata = data[offset:offset + size]
            assert len(metadata) == size <= raw_size
            assert metadata[:8] == b"XIAOMETA" and struct.unpack_from("<I", metadata, 12)[0] == size
            return metadata
    raise ValueError("COFF 缺少 .xiaomta")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("delivery", type=Path)
    parser.add_argument("compat", type=Path)
    args = parser.parse_args()
    output = Path(__file__).resolve().parent
    target = args.delivery.parent
    matrix_file = args.compat / "matrix.json"
    matrix = read_json(matrix_file)
    roots = {
        "native": "carrier_native_matches_vm",
        "replay": "carrier_replays_xiaoc_and_xar",
        "control": "carrier_capabilities_and_run_control",
        "isolation": "carrier_types_ir_tac",
    }
    archive = output / "windows-artifacts.zip"
    entries = {}
    with ZipFile(archive, "w", compression=ZIP_DEFLATED, compresslevel=6) as bundle:
        def add(name, path, data=None, expected=None):
            data = path.read_bytes() if data is None else data
            assert name not in entries, name
            digest = sha(data)
            if expected is not None:
                assert digest == expected, path
            entries[name] = {"source": str(path), "bytes": len(data), "sha256": digest}
            bundle.writestr(name, data)

        for group, test in roots.items():
            directory, = args.delivery.glob(f"b4c-{test}-*")
            for path in sorted(directory.rglob("*")):
                relative = path.relative_to(directory)
                if path.is_file() and not {"cache", "home"}.intersection(relative.parts):
                    add(f"{group}/{relative.as_posix()}", path)
            for path in directory.glob("*/o*-verification.json"):
                receipt = read_json(path)
                assert receipt["verification"] == "complete"
                assert receipt["declared"] == receipt["observed"] and not receipt["unclassified"]
                for key in ("image", "llvm", "map"):
                    file = receipt[key]
                    relative = Path(file["path"]).relative_to(directory.resolve()).as_posix()
                    assert entries[f"native/{relative}"]["sha256"] == file["sha256"]
                image = Path(receipt["image"]["path"])
                metadata = coff_metadata(image.read_bytes())
                assert struct.unpack_from("<QQQI", metadata, 16) == (65557, 65557, 0, 29)
                add(f"native/{image.parent.name}/{image.stem}.xiaomta", image, metadata)
            if group == "replay":
                for path in directory.glob("*/main.xar"):
                    with ZipFile(path) as xar:
                        index = xar.read("META-INF/xiao/index.pb")
                    add(f"replay/{path.parent.name}/index.pb", path, index)

        for path in sorted(args.compat.iterdir()):
            if path.is_file():
                add(f"compat/{path.name}", path)
        add("compat/source.txt", args.compat / "source/source.txt")
        for version, tool in matrix["cores"].items():
            add(f"tools/core-{version}.exe", Path(tool["path"]), expected=tool["sha256"])
        for version in ("28", "29"):
            runtime = matrix["runtimes"][version]
            add(f"tools/runtime-{version}.lib", Path(runtime["path"]), expected=runtime["sha256"])
        add("version/core-connected-28.exe", target / "xiao-core-connected-28.exe")
        for case, files in {
            "smoke": ("main.xiao", "retry28-0.ll", "retry28-3.ll"),
            "version-control": ("main.xiao", "before28-0.ll", "before28-3.ll", "retry28-0.ll", "retry28-3.ll"),
            "c-probe": ("probe.exe", "probe.exe.map", "release.tsv", "cancel"),
        }.items():
            for name in files:
                add(f"{case}/{name}", target / case / name)

    with ZipFile(archive) as bundle:
        assert set(bundle.namelist()) == set(entries)
        for name, item in entries.items():
            data = bundle.read(name)
            assert len(data) == item["bytes"] and sha(data) == item["sha256"], name
    shutil.copyfile(matrix_file, output / "compatibility-matrix.json")
    digest = sha(archive.read_bytes())
    manifest = {"archive": archive.name, "bytes": archive.stat().st_size, "sha256": digest, "entries": entries}
    (output / "windows-artifact-manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(f"B4C ZIP 原件 {len(entries)} 件逐件验证通过，SHA-256 {digest}")


if __name__ == "__main__":
    main()
