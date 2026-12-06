"""校验并封存 B5C 的原生、便携、隔离和兼容原件。"""

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import struct
from zipfile import ZIP_DEFLATED, ZipFile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def coff_metadata(data):
    """复用同布局的 B4 COFF 只读节提取。"""
    b4 = Path(__file__).resolve().parents[2] / "20o-b4/entry-20261202-b4c/pack-evidence.py"
    spec = importlib.util.spec_from_file_location("b4_pack", b4)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.coff_metadata(data)


def pack(args):
    output = Path(__file__).resolve().parent
    archive = output / "windows-artifacts.zip"
    manifest = {}
    with ZipFile(archive, "w", ZIP_DEFLATED, compresslevel=6) as bundle:
        def add(name, data):
            assert name not in manifest, name
            bundle.writestr(name, data)
            manifest[name] = {"bytes": len(data), "sha256": sha(data)}

        for group in ("native", "replay", "isolation", "control", "compatibility", "pre_version", "c_probe"):
            root = getattr(args, group).resolve()
            files = list(root.glob("*"))
            if group in ("native", "replay"):
                files = list(root.glob("*/*"))
            if group == "pre_version":
                files.extend(root.parent.glob("pre-version*.py"))
            for path in sorted(files):
                if path.is_file():
                    relative = path.relative_to(root).as_posix() if path.is_relative_to(root) else path.name
                    add(f"{group}/{relative}", path.read_bytes())
            if group == "native":
                for path in sorted(root.glob("*/*-verification.json")):
                    result = json.loads(path.read_bytes())
                    assert result["verification"] == "complete" and not result["unclassified"]
                    assert result["observed"] == result["declared"]
                    for key in ("image", "map", "llvm"):
                        file = Path(result[key]["path"])
                        key_in_zip = f"native/{file.relative_to(root).as_posix()}"
                        assert manifest[key_in_zip]["sha256"] == result[key]["sha256"]
                    image = Path(result["image"]["path"])
                    metadata = coff_metadata(image.read_bytes())
                    assert struct.unpack_from("<QQQI", metadata, 16) == (65558, 65558, 0, 30)
                    add(f"native/{image.parent.name}/{image.stem}.xiaomta", metadata)
            if group == "replay":
                for path in sorted(root.glob("*/main.xar")):
                    with ZipFile(path) as xar:
                        add(f"replay/{path.parent.name}/index.pb", xar.read("META-INF/xiao/index.pb"))
    with ZipFile(archive) as bundle:
        assert set(bundle.namelist()) == set(manifest)
        for name, item in manifest.items():
            data = bundle.read(name)
            assert len(data) == item["bytes"] and sha(data) == item["sha256"], name
    matrix = json.loads((args.compatibility / "matrix.json").read_bytes())
    write_json(output / "compatibility-matrix.json", matrix)
    digest = sha(archive.read_bytes())
    write_json(output / "windows-artifact-manifest.json", {
        "archive": archive.name, "bytes": archive.stat().st_size, "sha256": digest, "entries": manifest,
    })
    print(f"B5C 逐件重读 {len(manifest)} 项，SHA-256 {digest}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("native", "replay", "isolation", "control", "compatibility", "pre-version", "c-probe"):
        parser.add_argument(f"--{name}", type=Path, required=True)
    pack(parser.parse_args())
