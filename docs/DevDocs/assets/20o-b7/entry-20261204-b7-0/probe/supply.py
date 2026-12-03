"""Extract original license bytes and bind every package in the three probe locks."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import tarfile
import tomllib
import urllib.request
import zipfile

HERE = Path(__file__).resolve().parent
PROFILES = ("selected", "rustcrypto", "openssl")
TARGETS = {
    "windows": "x86_64-pc-windows-msvc",
    "linux": "x86_64-unknown-linux-gnu",
    "macos": "aarch64-apple-darwin",
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read_url(url):
    request = urllib.request.Request(url, headers={"User-Agent": "Xiao-B7-0"})
    last_error = None
    for _ in range(3):
        try:
            with urllib.request.urlopen(request, timeout=30) as response:
                return response.read()
        except OSError as error:
            last_error = error
    raise last_error


def index_path(name):
    if len(name) < 3:
        return f"{len(name)}/{name}"
    if len(name) == 3:
        return f"3/{name[0]}/{name}"
    return f"{name[:2]}/{name[2:4]}/{name}"


def legal(member):
    name = PurePosixPath(member.name).name.lower()
    return member.isfile() and name.startswith(("license", "licence", "copying", "copyright", "notice", "unlicense", "third-party", "third_party"))


def package_evidence(package, cache):
    name, version, digest = (package[field] for field in ("name", "version", "checksum"))
    key = f"{name}-{version}"
    base = f"https://static.crates.io/crates/{name}/{key}.crate"
    url = f"https://index.crates.io/{index_path(name)}"
    cached = next(iter(sorted(cache.glob(f"cargo-*/registry/cache/*/{key}.crate"))), None)
    if not cached and (cache / "sources" / f"{key}.crate").is_file():
        cached = cache / "sources" / f"{key}.crate"
    data = cached.read_bytes() if cached else read_url(base)
    if sha(data) != digest:
        raise ValueError(f"crate archive differs from lock: {key}")
    package_index = [json.loads(line) for line in read_url(url).splitlines()]
    selected = next(row for row in package_index if row["vers"] == version)
    if selected["cksum"] != digest:
        raise ValueError(f"sparse index differs from lock: {key}")

    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        members = {member.name: member for member in archive.getmembers()}
        manifest = tomllib.loads(archive.extractfile(f"{key}/Cargo.toml").read().decode("utf-8"))["package"]
        vcs_file = f"{key}/.cargo_vcs_info.json"
        vcs = json.load(archive.extractfile(vcs_file)) if vcs_file in members else None
        licenses = {path: archive.extractfile(member).read() for path, member in members.items() if legal(member)}
        license_file = manifest.get("license-file")
        if license_file:
            path = f"{key}/{license_file}"
            licenses[path] = archive.extractfile(path).read()
        packaged_license_texts = bool(licenses)
        if not licenses and key == "r-efi-6.0.0":
            for file in ("AUTHORS", "README.md"):
                path = f"{key}/{file}"
                licenses[path] = archive.extractfile(path).read()
        if not licenses:
            raise ValueError(f"crate has no packaged license bytes: {key}")
        if name == "webpki-roots":
            roots_digest = sha(archive.extractfile(f"{key}/src/lib.rs").read())
        else:
            roots_digest = None

    row = {
        "name": name, "version": version, "archive_url": base, "archive_bytes": len(data),
        "sha256": digest, "sparse_index": {"url": url, "yanked": selected["yanked"]},
        "repository": manifest.get("repository"), "license_expression": manifest.get("license"),
        "source": vcs, "locks": [], "packaged_license_texts": packaged_license_texts,
        "license_files": [{"path": key, "bytes": len(data), "sha256": sha(data)}
                          for key, data in sorted(licenses.items())],
    }
    if roots_digest:
        row["trust_anchors_source_sha256"] = roots_digest
    return key, row, licenses


def resolved_features(path):
    doc = json.loads(path.read_bytes())
    packages = {p["id"]: p for p in doc["packages"]}
    return {f"{p['name']}-{p['version']}": sorted(node["features"])
            for node in doc["resolve"]["nodes"] if (p := packages[node["id"]])["source"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path, help="root of isolated cargo-*/ caches and raw/ attempts")
    parser.add_argument("output", type=Path, help="new output directory")
    args = parser.parse_args()
    args.output.mkdir(parents=True)
    packages, profiles = {}, {}
    for profile in PROFILES:
        directory = HERE / profile
        lock = (directory / "Cargo.lock").read_bytes()
        names = []
        for pkg in tomllib.loads(lock.decode("utf-8"))["package"]:
            if pkg.get("source"):
                key = f"{pkg['name']}-{pkg['version']}"
                packages[key] = pkg
                names.append(key)
        targets = {}
        for label, target in TARGETS.items():
            attempts = sorted((args.cache / "raw" / label).glob(f"{profile}-*/metadata.json"))
            metadata = next(path.with_suffix(".stdout") for path in reversed(attempts)
                            if json.loads(path.read_bytes())["exit"] == 0)
            targets[target] = {
                "metadata_receipt": metadata.relative_to(args.cache / "raw").as_posix(),
                "features": resolved_features(metadata),
            }
        profiles[profile] = {
            "manifest": f"probe/{profile}/Cargo.toml", "lock": f"probe/{profile}/Cargo.lock",
            "lock_sha256": sha(lock), "locked_packages": sorted(names),
            "direct": tomllib.loads((directory / "Cargo.toml").read_text(encoding="utf-8"))["dependencies"],
            "targets": targets,
        }
    evidence, licenses = {}, {}
    with ThreadPoolExecutor(max_workers=10) as pool:
        for key, row, legal_files in pool.map(lambda pkg: package_evidence(pkg, args.cache), packages.values()):
            row["locks"] = [p for p in PROFILES if key in profiles[p]["locked_packages"]]
            evidence[key] = row
            licenses.update(legal_files)
        print(key, len(legal_files), "yanked=" + str(row["sparse_index"]["yanked"]), flush=True)

    with zipfile.ZipFile(args.output / "licenses.zip", "w") as archive:
        for path, data in sorted(licenses.items()):
            archive.writestr(zipfile.ZipInfo(path), data, compress_type=zipfile.ZIP_DEFLATED)
    snapshot = {"profiles": profiles, "packages": dict(sorted(evidence.items())),
                "license_archive": "probe/licenses.zip", "license_archive_sha256": sha((args.output / "licenses.zip").read_bytes())}
    (args.output / "supply.json").write_text(json.dumps(snapshot, indent=2) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
