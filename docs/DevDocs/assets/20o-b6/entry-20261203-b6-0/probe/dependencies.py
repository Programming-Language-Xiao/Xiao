"""Record active Cargo profiles and the license bytes from the locked crates."""

import hashlib
import json
from pathlib import Path, PurePosixPath
import subprocess
import tarfile
import tomllib

from run import PROFILES, RUST

HERE = Path(__file__).resolve().parent


def main(target, cache):
    active = {}
    for profile, features in PROFILES.items():
        command = ["cargo", f"+{RUST}", "tree", "--locked", "--offline", "--target", target,
                   "-e", "normal,build", "--prefix", "none", "--no-dedupe", "-f", "{p}|{f}", *features]
        print("$ " + json.dumps(command), flush=True)
        result = subprocess.run(command, cwd=HERE, text=True, encoding="utf-8", check=True, capture_output=True)
        print(result.stdout, end="")
        print(f"[exit {result.returncode}]")
        active[profile] = {}
        for line in result.stdout.splitlines():
            package, enabled = line.split("|", 1)
            name, version = package.split(" ")[:2]
            if name != "xiao-b6-host-probe":
                active[profile][f"{name}-{version.removeprefix('v')}"] = sorted(filter(None, enabled.split(",")))

    locked = (HERE / "Cargo.lock").read_bytes()
    packages = []
    for crate in tomllib.loads(locked.decode("utf-8"))["package"]:
        if "checksum" not in crate:
            continue
        label = f"{crate['name']}-{crate['version']}"
        package_path = cache / f"{label}.crate"
        assert hashlib.sha256(package_path.read_bytes()).hexdigest() == crate["checksum"], label
        with tarfile.open(package_path) as archive:
            package_manifest = archive.extractfile(f"{label}/Cargo.toml").read().decode("utf-8")
            package = tomllib.loads(package_manifest)["package"]
            license_files = {}
            for member in archive.getmembers():
                name = PurePosixPath(member.name)
                if member.isfile() and name.name.startswith(("LICENSE", "UNLICENSE", "COPYING", "NOTICE")):
                    assert ".." not in name.parts and name.parts[0] == label
                    license_bytes = archive.extractfile(member).read()
                    local = PurePosixPath("licenses") / name
                    destination = HERE / local
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    if destination.exists():
                        assert destination.read_bytes() == license_bytes
                    else:
                        destination.write_bytes(license_bytes)
                    license_files[str(local)] = hashlib.sha256(license_bytes).hexdigest()
            assert license_files, label
            packages.append({
                "name": crate["name"], "version": crate["version"], "source": crate["source"],
                "crate_sha256": crate["checksum"], "license": package["license"],
                "declared_rust_version": package.get("rust-version"),
                "license_files_sha256": license_files,
                "enabled_features": {profile: enabled[label] for profile, enabled in active.items() if label in enabled},
                "locked_dependencies": crate.get("dependencies", []),
            })
            print(f"{label} {crate['checksum']} {package['license']} {len(license_files)} license files")
    assert len(active["selected"]) == 8
    assert len(active["high-level"]) == 5
    assert not active["baseline"]
    manifest = {"schema_version": 1, "rust_toolchain": RUST, "probe_lock_sha256": hashlib.sha256(locked).hexdigest(),
                "feature_tree_target": target, "packages": packages}
    (HERE / "dependencies.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser()
    parser.add_argument("target")
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    main(args.target, args.cache)
