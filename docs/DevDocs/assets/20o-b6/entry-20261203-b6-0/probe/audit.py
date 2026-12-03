"""Audit the B6-0 receipt against the current checkout and captured evidence."""

import hashlib
import json
from pathlib import Path
import subprocess
import tomllib

ENTRY = Path(__file__).resolve().parent.parent
ROOT = ENTRY.parents[4]
FREEZE_DOC = "docs/DevDocs/20o-b6-0-freeze.md"
PLAN_DOC = "docs/DevDocs/20o-b6-native-tools-plan.md"


def load(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(*arguments):
    command = ["cmd.exe", "/c", "git", *arguments]
    print("$ " + json.dumps(command), flush=True)
    result = subprocess.run(command, cwd=ROOT, text=True, encoding="utf-8", capture_output=True, check=True)
    print(result.stdout, end="")
    print(f"[exit {result.returncode}]")
    return result.stdout.splitlines()


def check_workspace(receipt):
    baseline = receipt["baseline"]
    assert git("log", "-1", "--format=%H%n%T") == [baseline["commit"], baseline["tree"]]
    assert git("rev-parse", "HEAD:stdlib") == [baseline["stdlib_tree"]]
    allowed = {FREEZE_DOC, PLAN_DOC}
    asset_prefix = ENTRY.relative_to(ROOT).as_posix() + "/"
    status = git("status", "--porcelain=v1", "--untracked-files=all")
    paths = {record[3:].strip('"') for record in status}
    assert allowed.issubset(paths) and all(p in allowed or p.startswith(asset_prefix) for p in paths)
    assert all(record[:2] in (" M", "??") for record in status)
    for name, digest in baseline["protected_sha256"].items():
        assert sha(ROOT / name) == digest, name
    git("diff", "--check")
    print(f"scope: {len(paths)} paths, only B6 planning and evidence")


def check_contract(contract, article):
    baseline = {
        "ABI_MAJOR_VERSION": ("xiao-runtime-abi/src/lib.rs", 1),
        "ABI_MINOR_VERSION": ("xiao-runtime-abi/src/lib.rs", 22),
        "CODEGEN_VERSION": ("xiao-codegen-llvm/src/lib.rs", 30),
        "ARCHIVE_INDEX_SCHEMA_MINOR": ("xiao-artifacts/src/lib.rs", 1),
        "STDLIB_INTERFACE_VERSION": ("xiao-standard-library/src/lib.rs", 1),
        "TAC_BYTECODE_ABI_VERSION": ("xiao-bytecode/src/lower/mod.rs", 1),
    }
    crates = ROOT / "core/rust/crates"
    for name, (path, value) in baseline.items():
        assert f"pub const {name}: u32 = {value};" in (crates / path).read_text(encoding="utf-8"), name
    versions = contract["candidate_versions"]
    assert (versions["runtime_abi"], versions["generator"], versions["archive_index"]) == ("1.23", 31, "1.1")
    intrinsic = load(crates / "xiao-intrinsics/intrinsics.json")["intrinsics"]
    assert max(item["id"] for item in intrinsic if item["status"] == "active") == 125
    assert any(item["id"] == 100 and item["status"] == "tombstone" for item in intrinsic)

    proposed = []
    for module in contract["modules"]:
        assert module["capability_mask"] == 0
        for operation in module["functions"]:
            proposed.append(operation["id"])
            assert operation["signature"] in article
            assert operation["c_symbol"] == "xiao_runtime_" + operation["intrinsic"]
            assert operation["effect"] == "allocates"
    assert proposed == list(range(126, 138))
    codes = {item["code"] for item in contract["error_codes"]}
    assert len(codes) == len(contract["error_codes"])
    for code in codes:
        assert code in article, code
    for name in ("regex", "compression", "fmt"):
        for key, limit in contract[name]["limits"].items():
            assert limit["min"] <= limit["max"] and limit["error"] in codes, (name, key)
            assert str(limit["max"]) in article or f'{limit["max"]:,}' in article, (name, key)
    print(f"contract: {len(proposed)} signatures, {len(codes)} unique errors, limits and baseline versions checked")


def check_dependencies(contract):
    paths = contract["dependency_resolution"]
    lock = ENTRY / paths["lock"]
    metadata = load(ENTRY / paths["metadata"])
    assert sha(lock) == paths["lock_sha256"] == metadata["probe_lock_sha256"]
    lock_by_name = {pkg["name"]: pkg for pkg in tomllib.loads(lock.read_text(encoding="utf-8"))["package"]}
    manifest = tomllib.loads((ENTRY / paths["manifest"]).read_text(encoding="utf-8"))["dependencies"]
    selected = {}
    license_count = 0
    for package in metadata["packages"]:
        name = package["name"]
        assert lock_by_name[name]["checksum"] == package["crate_sha256"]
        assert lock_by_name[name]["version"] == package["version"]
        if paths["selected_profile"] in package["enabled_features"]:
            selected[name] = package["version"]
        for license_file, digest in package["license_files_sha256"].items():
            assert sha(ENTRY / "probe" / license_file) == digest, license_file
            license_count += 1
    assert len(selected) == paths["active_packages"] == 8
    for name, info in paths["direct"].items():
        edge = manifest[name]
        assert edge["version"] == "=" + selected[name] == "=" + info["version"]
        assert not edge["default-features"] and edge["features"] == info["features"]
    assert {name: version for name, version in selected.items() if name not in paths["direct"]} == paths["transitive"]
    for name in set(paths["transitive"]) | {"adler2", "crc32fast", "flate2"}:
        for product_lock in ("core/rust/Cargo.lock", "tests/benchmarks/Cargo.lock"):
            content = tomllib.loads((ROOT / product_lock).read_text(encoding="utf-8"))
            assert any(pkg["name"] == name and pkg["checksum"] == lock_by_name[name]["checksum"] for pkg in content["package"])
    print(f"dependencies: {len(selected)} selected crates, {license_count} original license files")


def check_evidence(contract, receipt):
    for name, digest in receipt["evidence_sha256"].items():
        assert sha(ROOT / name) == digest, name
    for name in ("docs", "layout", "b1_fmt"):
        gate = receipt["gates"][name]
        assert gate["exit"] == 0
        assert (ENTRY / gate["log"]).read_text(encoding="utf-8-sig").rstrip().endswith("[exit 0]")
    probe = receipt["host_probe"]
    for platform in ("windows", "linux", "macos"):
        log = (ENTRY / probe[platform]["log"]).read_text(encoding="utf-8")
        exits = [line for line in log.splitlines() if line.startswith("[exit ")]
        assert set(exits) == {"[exit 0]"} and len(exits) == (14 if platform == "macos" else 11), platform
        assert contract["dependency_resolution"]["lock_sha256"] in log
    assert probe["macos"]["native"]["status"] == "pending_b6d"
    tutorials = load(ENTRY / contract["tutorials"])
    assert len(tutorials["examples"]) == 3 and tutorials["exit_code"] == 0 and tutorials["stderr_utf8"] == ""
    fixtures = {example["module"] for example in tutorials["examples"]}
    assert fixtures == {module["canonical"] for module in contract["modules"]}
    assert (ENTRY / "logs/tutorial-syntax.log").read_text(encoding="utf-8").count("diagnostics=0") == 6
    assert receipt["b6_started"] is False and receipt["decisions_approved"] is False
    assert receipt["decisions_pending"] == contract["decisions_pending"]
    print(f"evidence: {len(receipt['evidence_sha256'])} SHA-256 entries, gates, 6 syntax checks and 3 tutorial goldens")


def main():
    contract = load(ENTRY / "freeze.json")
    receipt = load(ENTRY / "closeout.json")
    article = (ROOT / FREEZE_DOC).read_text(encoding="utf-8")
    check_workspace(receipt)
    check_contract(contract, article)
    check_dependencies(contract)
    check_evidence(contract, receipt)


if __name__ == "__main__":
    main()
