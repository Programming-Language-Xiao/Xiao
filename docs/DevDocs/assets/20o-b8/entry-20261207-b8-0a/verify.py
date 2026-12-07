"""离线复算 B8-0A 证据与工作树范围。"""
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib
from zipfile import ZipFile

ENTRY = Path(__file__).resolve().parent
REPO = ENTRY.parents[4]
PRIOR = ENTRY.with_name("entry-20261207-b8-0")
PLAN = "docs/DevDocs/20o-b8-http-plan.md"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def git(*arguments):
    executable = ["cmd", "/d", "/c", "git"] if os.name == "nt" else ["git"]
    return subprocess.check_output(executable + list(arguments), cwd=REPO)


def main():
    evidence = read(ENTRY / "evidence.json")
    dependencies = read(ENTRY / "dependencies.json")
    recommendation = read(ENTRY / "signoff-recommendation.json")
    baseline = evidence["baseline"]
    commit = baseline["commit"]
    assert git("show", "-s", "--format=%T", commit).decode().strip() == baseline["tree"]
    for name, expected in baseline["frozen_inputs"].items():
        path = PRIOR / name
        assert digest(path) == expected
        assert sha256(git("show", f"{commit}:{path.relative_to(REPO).as_posix()}")).hexdigest() == expected
    assert recommendation["freeze_sha256"] == baseline["frozen_inputs"]["freeze.json"]
    assert not recommendation["product_implementation_authorized"] and not dependencies["product_approved"]

    freeze = read(PRIOR / "freeze.json")
    cases = evidence["negative_cases"]
    assert [case["id"] for case in cases] == [f"N{number:02}" for number in range(1, 12)]
    for frozen, observed in zip(freeze["negative_cases"], cases, strict=True):
        assert all(observed[key] == value for key, value in frozen.items())
        assert observed["observation"] and observed["sources"] and observed["remaining"]
        assert not observed["product_verified"]
        for source in observed["sources"]:
            if source.startswith("https://"):
                continue
            relative, _, member = source.partition("#")
            path = ENTRY / relative
            assert path.is_file(), source
            if member:
                with ZipFile(path) as archive:
                    assert member in archive.namelist(), source

    for name, expected in evidence["deliverables"].items():
        assert digest(ENTRY / name) == expected, name
    for link in re.findall(r"\]\(([^)]+)\)", (ENTRY / "README.md").read_text(encoding="utf-8")):
        if not link.startswith("https://"):
            assert (ENTRY / link.split("#", 1)[0]).is_file(), link
    for name, probe in dependencies["isolated_candidates"].items():
        lock = ENTRY / probe["lock"]
        assert digest(lock) == probe["lock_sha256"], name
        raw = tomllib.loads(lock.read_text(encoding="utf-8"))
        assert sorted(f"{p['name']}-{p['version']}" for p in raw["package"] if "checksum" in p) == probe["packages"]
        for package in raw["package"]:
            if "checksum" in package:
                entry = dependencies["supply"]["packages"][f"{package['name']}-{package['version']}"]
                assert entry["sha256"] == package["checksum"] and not entry["yanked"]

    for role, record in evidence["candidate_runs"].items():
        if role == "darwin":
            assert record["native_smoke"] == "unavailable"
            continue
        receipt = read(ENTRY / record["receipt"])
        assert receipt["native_target"] == record["target"]
        for name, probe in receipt["probes"].items():
            assert all(digest(ENTRY / "probe" / name / path) == expected for path, expected in probe["inputs"].items())
        assert all(cmd["exit"] == cmd["expected"] for cmd in receipt["commands"])

    resolver_probe = read(ENTRY / evidence["candidate_runs"]["windows"]["cares_receipt"])
    assert resolver_probe["lock_sha256"] == digest(ENTRY / "probe/cares/Cargo.lock")
    assert resolver_probe["source_sha256"] == digest(ENTRY / "probe/cares/src/main.rs")
    assert resolver_probe["build_exit"] == resolver_probe["smoke_exit"] == 0

    merge = dependencies["merge"]
    assert merge["product_files_unchanged"]
    with ZipFile(ENTRY / merge["source"]) as raw:
        for name, variant in merge["variants"].items():
            for role, lock in variant["locks"].items():
                assert sha256(raw.read(f"{name}-{role}.lock")).hexdigest() == lock["sha256"]
                assert len(lock["changes"]["added"]) == evidence["lock_merge"][
                    "httparse_packages_added" if name == "httparse" else "with_c_ares_packages_added"][role]

    supply = dependencies["supply"]
    assert digest(ENTRY / supply["archive"]) == supply["sha256"]
    assert digest(ENTRY / merge["source"]) == merge["sha256"]
    with ZipFile(ENTRY / supply["archive"]) as raw:
        for name, package in supply["packages"].items():
            index = json.loads(raw.read(f"index/{name}.json"))
            assert index["cksum"] == package["sha256"] and not index["yanked"]
            licenses = package["licenses"]
            fallback = package.get("upstream_license_fallback", {}).get("licenses", {})
            fallback |= package.get("historical_license_sources", {})
            assert licenses or fallback, name
            for path, expected in licenses.items():
                assert sha256(raw.read(path)).hexdigest() == expected
            for path, identity in fallback.items():
                assert sha256(raw.read(path)).hexdigest() == identity["sha256"]
        for data in dependencies["advisories"]["rustsec"]["results"].values():
            output = json.loads(raw.read(data["output_member"]).decode("utf-8-sig"))
            assert output["warnings"] == data["warnings"] == {}
            assert output["vulnerabilities"]["count"] == data["vulnerabilities"] == 0

    touched = git("diff", "--name-only", "-z", commit) + git("ls-files", "--others", "--exclude-standard", "-z")
    prefix = ENTRY.relative_to(REPO).as_posix() + "/"
    assert all(path == PLAN or path.startswith(prefix) for path in touched.decode("utf-8").split("\0") if path)
    print("B8-0A 复算通过。N01–N11、四份探针锁、候选平台记录、冻结与签收摘要和产品范围。")


if __name__ == "__main__":
    main()
