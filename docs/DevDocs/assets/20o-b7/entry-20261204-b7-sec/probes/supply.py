"""用发行锁核对 RustSec、sparse index、许可证及三目标 Cargo 特性。"""

import argparse
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import tarfile
import tomllib
from urllib.request import Request, urlopen

from replay import LOGS, save_json


TARGETS = ("x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-apple-darwin")
LOCKS = {"workspace": "core/rust/Cargo.lock", "benchmarks": "tests/benchmarks/Cargo.lock"}
LICENSE_PREFIXES = ("license", "licence", "copying", "copyright", "notice", "unlicense",
                    "third-party", "third_party")


def capture(label, command, root):
    result = subprocess.run(command, cwd=root, capture_output=True, timeout=240)
    (LOGS / f"{label}.stdout.log").write_bytes(result.stdout)
    (LOGS / f"{label}.stderr.log").write_bytes(result.stderr)
    return {"command": list(map(str, command)), "exit": result.returncode,
            "stdout": f"{label}.stdout.log", "stderr": f"{label}.stderr.log"}, result.stdout


def sha(data):
    return hashlib.sha256(data).hexdigest()


def get(url):
    request = Request(url, headers={"User-Agent": "Xiao-B7-SEC read-only review"})
    for attempt in range(3):
        try:
            with urlopen(request, timeout=20) as response:
                return response.read(), response.headers.get("Date")
        except OSError:
            if attempt == 2:
                raise


def sparse_path(name):
    if len(name) <= 2:
        return f"{len(name)}/{name}"
    if len(name) == 3:
        return f"3/{name[0]}/{name}"
    return f"{name[:2]}/{name[2:4]}/{name}"


def package_evidence(task):
    (name, version), (checksum, locks), cache = task
    key = f"{name}-{version}"
    sparse_url = f"https://index.crates.io/{sparse_path(name)}"
    archive_url = f"https://static.crates.io/crates/{name}/{key}.crate"
    result = {"name": name, "version": version, "sha256": checksum, "locks": locks,
              "sparse_url": sparse_url, "archive_url": archive_url}
    try:
        index, date = get(sparse_url)
        selected = next(row for line in index.splitlines() if (row := json.loads(line))["vers"] == version)
        result.update(index_http_date=date, index_entry=selected)
        if selected["cksum"] != checksum:
            raise ValueError("在线索引校验和与锁不符")
    except (ValueError, OSError, StopIteration) as error:
        result["index_error"] = str(error) or type(error).__name__
    try:
        local = next(iter(sorted(cache.glob(f"*/{key}.crate"))), None)
        archive_data = local.read_bytes() if local else get(archive_url)[0]
        if sha(archive_data) != checksum:
            raise ValueError("crate 包摘要与锁不符")
        with tarfile.open(fileobj=io.BytesIO(archive_data)) as archive:
            manifest = tomllib.loads(archive.extractfile(f"{key}/Cargo.toml").read().decode("utf-8"))["package"]
            legal = []
            for member in archive.getmembers():
                basename = PurePosixPath(member.name).name.lower()
                if member.isfile() and (basename.startswith(LICENSE_PREFIXES)
                                        or member.name == f"{key}/{manifest.get('license-file')}"):
                    data = archive.extractfile(member).read()
                    legal.append({"path": member.name, "bytes": len(data), "sha256": sha(data)})
            result.update(archive_bytes=len(archive_data), license=manifest.get("license"),
                          license_file=manifest.get("license-file"), license_files=legal)
            if name == "webpki-roots":
                result["trust_anchors_sha256"] = sha(archive.extractfile(f"{key}/src/lib.rs").read())
    except (ValueError, OSError, KeyError, tarfile.TarError) as error:
        result["archive_error"] = str(error)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot", type=Path)
    parser.add_argument("scanner", type=Path)
    parser.add_argument("database_archive", type=Path)
    args = parser.parse_args()
    root = args.snapshot.resolve()
    tool = args.scanner.resolve()
    db_archive = args.database_archive.resolve()
    LOGS.mkdir(exist_ok=True)
    timestamp = datetime.now(timezone.utc).isoformat()
    upstream, ref = capture("rustsec-upstream", ["cmd.exe", "/d", "/c", "git", "ls-remote",
                            "https://github.com/RustSec/advisory-db.git", "HEAD"], root)
    upstream["head"] = ref.decode("ascii").split()[0] if not upstream["exit"] else None
    freeze_dir = root / "docs/DevDocs/assets/20o-b7/entry-20261204-b7-0"
    frozen = json.loads((freeze_dir / "advisories.json").read_bytes())
    if sha(db_archive.read_bytes()) != frozen["rustsec_database"]["archive"]["sha256"]:
        raise SystemExit("RustSec 快照摘要与冻结件不符")
    if sha(tool.read_bytes()) != frozen["scanner"]["binary"]["sha256"]:
        raise SystemExit("RustSec 工具摘要与冻结件不符")
    db_commit = frozen["rustsec_database"]["commit"]
    db_dir = root.parent / "rustsec"
    db_dir.mkdir(exist_ok=True)
    with tarfile.open(db_archive) as db:
        db.extractall(db_dir, filter="data")
    db_path = db_dir / f"advisory-db-{db_commit}"
    package_sources, audits, locked, hashes = {}, {}, {}, {}
    for scope, path in LOCKS.items():
        lock_data = (root / path).read_bytes()
        hashes[scope] = sha(lock_data)
        audits[scope], _ = capture(f"rustsec-final-{scope}", [tool, "audit", "--no-fetch", "--no-yanked",
                                   "--db", db_path, "--json", "--file", path], root)
        locked[scope] = []
        for package in tomllib.loads(lock_data.decode("utf-8"))["package"]:
            if "source" not in package:
                continue
            if package["source"] != "registry+https://github.com/rust-lang/crates.io-index":
                raise ValueError(f"尚未覆盖的依赖源 {package['source']}")
            key = package["name"], package["version"]
            checksum, scopes = package_sources.setdefault(key, (package["checksum"], []))
            if checksum != package["checksum"]:
                raise ValueError(f"同一版本在双锁中存在不同校验和 {key}")
            scopes.append(scope)
            locked[scope].append(key)
    cache = Path(os.environ.get("CARGO_HOME", str(Path.home() / ".cargo"))) / "registry/cache"
    with ThreadPoolExecutor(max_workers=10) as pool:
        packages = list(pool.map(package_evidence, ((key, value, cache)
                                                     for key, value in sorted(package_sources.items()))))

    selections = {"runtime": ("workspace", ["-p", "xiao-runtime"]),
                  "core": ("workspace", ["-p", "xiao-driver"]),
                  "workspace": ("workspace", ["--workspace"]),
                  "benchmarks": ("benchmarks", [])}
    trees, reachable = {}, {scope: set() for scope in LOCKS}
    for build, (scope, flags) in selections.items():
        for target in TARGETS:
            label = f"tree-{build}-{target}"
            command = ["cargo", "+1.96.0", "tree", "--frozen", "--color", "never", "--manifest-path",
                       str(Path(LOCKS[scope]).with_name("Cargo.toml")),
                       "--target", target, "-e", "no-dev", "--prefix", "none", "--format", "{p}\t{f}", *flags]
            entry, stdout = capture(label, command, root)
            entry["crates"] = {}
            for line in stdout.decode("utf-8").splitlines():
                match = re.fullmatch(r"([\w-]+) v(\S+)(?: \(proc-macro\))?\t([^\s]*)(?: \(\*\))?", line)
                if match:
                    name, version, features = match.groups()
                    if (name, version) in package_sources:
                        reachable[scope].add((name, version))
                        entry["crates"].setdefault(f"{name}@{version}", []).append(features.split(",") if features else [])
            trees[label] = entry
    detail, _ = capture("tree-core-rustls-inverse", ["cargo", "+1.96.0", "tree", "--frozen", "--color", "never",
                        "--manifest-path", "core/rust/Cargo.toml", "-p", "xiao-driver", "--target", TARGETS[0],
                        "-e", "features,no-dev", "-i", "rustls"], root)
    document = {"checked_utc": timestamp, "lock_sha256": hashes, "rustsec_upstream": upstream,
                "rustsec_commit": db_commit, "rustsec_archive_sha256": sha(db_archive.read_bytes()),
                "scanner_sha256": sha(tool.read_bytes()), "audits": audits, "packages": packages,
                "trees": trees, "rustls_inverse_tree": detail,
                "not_in_normal_build_graphs": {scope: sorted(set(keys) - reachable[scope])
                                               for scope, keys in locked.items()}}
    save_json(LOGS / "supply.json", document)
    index_good = all("index_error" not in p and "archive_error" not in p for p in packages)
    print(f"{len(packages)} registry packages, {sum(p.get('index_entry', {}).get('yanked', False) for p in packages)} yanked")
    return int(not index_good or upstream["head"] != db_commit or any(row["exit"] for row in trees.values())
               or any(row["exit"] for row in audits.values()))


if __name__ == "__main__":
    raise SystemExit(main())
