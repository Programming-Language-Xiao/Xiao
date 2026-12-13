"""核对候选锁、Cargo registry 发行包与许可证原文。"""
import argparse
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import tarfile
import tomllib
import zipfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def sparse_path(name):
    if len(name) < 3:
        return f"{len(name)}/{name}"
    if len(name) == 3:
        return f"3/{name[0]}/{name}"
    return f"{name[:2]}/{name[2:4]}/{name}"


def distribution(package, registry, archive):
    name, version, checksum = (package[key] for key in ("name", "version", "checksum"))
    key = f"{name}-{version}"
    cached, = list((registry / "cache").glob(f"index.crates.io-*/{key}.crate"))
    data = cached.read_bytes()
    if sha(data) != checksum:
        raise ValueError(f"发行包摘要与锁不符 {key}")
    cached_index = registry / "index" / cached.parent.name / ".cache" / sparse_path(name)
    entries = [json.loads(item) for item in cached_index.read_bytes().split(b"\0") if item.startswith(b"{")]
    entry, = [item for item in entries if item["vers"] == version]
    if entry["cksum"] != checksum or entry["yanked"]:
        raise ValueError(f"锁与索引校验和不符，或精确版本被撤回 {key}")
    archive.writestr(zipfile.ZipInfo(f"index/{key}.json"), json.dumps(entry, sort_keys=True).encode(),
                     compress_type=zipfile.ZIP_DEFLATED)

    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as crate:
        cargo_toml = crate.extractfile(f"{key}/Cargo.toml").read()
        metadata = tomllib.loads(cargo_toml.decode("utf-8"))["package"]
        vcs_member = f"{key}/.cargo_vcs_info.json"
        vcs = json.load(crate.extractfile(vcs_member)) if vcs_member in crate.getnames() else None
        licenses = {}
        for member in crate.getmembers():
            path = PurePosixPath(member.name)
            legal = path.name.lower().startswith((
                "licen", "copying", "notice", "copyright", "unlicense", "third-party", "third_party"
            ))
            declared = metadata.get("license-file")
            if member.isfile() and (legal or (declared and member.name == f"{key}/{declared}")):
                license_path = f"licenses/{member.name}"
                payload = crate.extractfile(member).read()
                archive.writestr(zipfile.ZipInfo(license_path), payload, compress_type=zipfile.ZIP_DEFLATED)
                licenses[license_path] = sha(payload)
        if not metadata.get("license") and not metadata.get("license-file"):
            raise ValueError(f"发行包缺许可证声明 {key}")
        archive.writestr(zipfile.ZipInfo(f"manifests/{key}.toml"), cargo_toml,
                         compress_type=zipfile.ZIP_DEFLATED)
    return {
        "name": name,
        "version": version,
        "sha256": checksum,
        "source": package["source"],
        "license": metadata.get("license"),
        "license_file": metadata.get("license-file"),
        "vcs": vcs,
        "repository": metadata.get("repository"),
        "rust_version": metadata.get("rust-version"),
        "yanked": entry["yanked"],
        "crate_url": f"https://static.crates.io/crates/{name}/{key}.crate",
        "licenses": licenses,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cargo_home", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent
    packages = {}
    for name in ("hyper", "actix-http"):
        lockfile = root / name / "Cargo.lock"
        for item in tomllib.loads(lockfile.read_text(encoding="utf-8"))["package"]:
            if "source" in item:
                packages[f"{item['name']}-{item['version']}"] = item

    args.out.mkdir(parents=True, exist_ok=True)
    archive_path = args.out / "supply.zip"
    with zipfile.ZipFile(archive_path, "w") as archive:
        rows = {
            key: distribution(package, args.cargo_home / "registry", archive)
            for key, package in sorted(packages.items())
        }
    (args.out / "supply.json").write_text(
        json.dumps(rows, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n"
    )
    without_files = [key for key, row in rows.items() if not row["licenses"]]
    print(f"精确发行包 {len(rows)}，撤回 0，未随包附许可证文本的包 {without_files}")


if __name__ == "__main__":
    main()
