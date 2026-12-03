"""逐件核验实验原件，并封存可回放的 B6 载体和验证记录。"""

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import struct
from zipfile import ZIP_DEFLATED, ZipFile


HERE = Path(__file__).resolve().parent
B4 = HERE.parents[1] / "20o-b4/entry-20261202-b4c/pack-evidence.py"
SPEC = importlib.util.spec_from_file_location("coff_evidence", B4)
b4 = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(b4)


def sha(data):
    """为清单、映像和元数据使用同一 SHA-256 表示。"""
    return hashlib.sha256(data).hexdigest()


def write_json(path, value):
    """按稳定的 UTF-8 编码写出可单独读取的清单。"""
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def validate_native(root, group, manifest, add):
    """核对四份原生产物的组件、哈希、验证结果及控制状态。"""
    reports = sorted(root.glob("*/*-verification.json"))
    assert len(reports) == 4, reports
    for path in reports:
        result = json.loads(path.read_bytes())
        assert result["verification"] == "complete" and not result["unclassified"], path
        assert result["observed"] == result["declared"], path
        metadata = result["metadata"]
        assert (metadata["runtime_abi_min"], metadata["runtime_abi_max"], metadata["generator_version"]) == (65559, 65559, 31)
        image = path.parent / path.name.replace("-verification.json", ".exe")
        for feature, file in [
            ("image", image), ("llvm", image.with_suffix(".ll")), ("map", image.with_suffix(".exe.map")),
        ]:
            if result[feature] is not None:
                key = f"{group}/{file.relative_to(root).as_posix()}"
                assert manifest[key]["sha256"] == result[feature]["sha256"], key
        for name, code, status in [
            ("success", None, 0), ("deadline", "X09-DRIVER-002", 2), ("cancel", "X09-DRIVER-001", 2),
        ]:
            run = next(run for run in result["runs"] if run["case"] == name)
            assert (run["exit"], run["control"]) == (status, code), (path, run)
        if result["object_format"] == "coff":
            raw = b4.coff_metadata(image.read_bytes())
            assert struct.unpack_from("<QQQI", raw, 16) == (65559, 65559, 0, 31)
            add(f"{group}/{image.parent.name}/{image.stem}.xiaomta", raw)


def pack(args):
    """写出原件与清单，再逐件重读确认。"""
    archive = HERE / "carrier-artifacts.zip"
    manifest = {}
    with ZipFile(archive, "w", ZIP_DEFLATED, compresslevel=6) as bundle:
        def add(name, data):
            """记录实际封存字节与摘要。"""
            assert name not in manifest, name
            bundle.writestr(name, data)
            manifest[name] = {"bytes": len(data), "sha256": sha(data)}

        for group in ("native", "linux_native", "replay", "isolation", "control", "compatibility",
                      "pre_version", "c_probe", "symbols", "recipes"):
            root = getattr(args, group).resolve()
            paths = root.glob("*/*") if group in {"native", "linux_native", "replay"} else root.glob("*")
            for path in sorted(paths):
                if path.is_file() and (group != "symbols" or path.suffix != ".exe"):
                    add(f"{group}/{path.relative_to(root).as_posix()}", path.read_bytes())
            if group in {"native", "linux_native"}:
                validate_native(root, group, manifest, add)
            if group == "replay":
                for path in sorted(root.glob("*/main.xar")):
                    with ZipFile(path) as xar:
                        add(f"replay/{path.parent.name}/index.pb", xar.read("META-INF/xiao/index.pb"))
    with ZipFile(archive) as bundle:
        assert set(bundle.namelist()) == set(manifest)
        for name, item in manifest.items():
            data = bundle.read(name)
            assert (len(data), sha(data)) == (item["bytes"], item["sha256"]), name
    matrix = json.loads((args.compatibility / "matrix.json").read_bytes())
    assert len(matrix["matrix"]) == 32
    write_json(HERE / "compatibility-matrix.json", matrix)
    digest = sha(archive.read_bytes())
    write_json(HERE / "carrier-artifact-manifest.json", {
        "archive": archive.name, "bytes": archive.stat().st_size, "sha256": digest, "entries": manifest,
    })
    print(f"B6C 逐件重读 {len(manifest)} 项，SHA-256 {digest}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("native", "linux-native", "replay", "isolation", "control", "compatibility",
                 "pre-version", "c-probe", "symbols", "recipes"):
        parser.add_argument(f"--{name}", type=Path, required=True)
    pack(parser.parse_args())
