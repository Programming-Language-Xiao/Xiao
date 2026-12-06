"""Recompute the B7-0 receipt, signatures, locks, vector and tutorial digests."""
import argparse
import csv
import hashlib
import hmac
import json
from pathlib import Path
import re
import tomllib
import zipfile

ENTRY = Path(__file__).resolve().parent
REPO = ENTRY.parents[4]
MODULES = {"hash": 2, "hmac": 2, "csprng": 3, "aead": 5, "tls": 10}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(file):
    return json.loads(file.read_bytes())


def check_identity(data, expected):
    assert expected["bytes"] == len(data)
    assert expected["sha256"] == sha(data)


def check_contract(doc):
    intrinsics = read(REPO / "core/rust/crates/xiao-intrinsics/intrinsics.json")["intrinsics"]
    assert next(row for row in intrinsics if row["id"] == 100)["status"] == "tombstone"
    assert max(row["id"] for row in intrinsics) == 137
    baseline = read(ENTRY.parents[1] / "20o-b6/entry-20261203-b6d/b7-handoff.json")
    assert baseline["b6_passed"] and not baseline["b7_started"]
    assert doc["baseline"]["b6_passed"] and not doc["baseline"]["b7_product_started"]
    assert doc["baseline"]["runtime_abi"] == baseline["versions"]["runtime_abi"] == "1.23"
    assert doc["baseline"]["generator"] == baseline["versions"]["generator"] == 31
    assert doc["status"] == "pending_signoff" and doc["review"]["status"] == "pending"
    assert doc["capability_proposal"]["current_known"] == 0xff
    assert doc["capability_proposal"]["current_default"] == doc["capability_proposal"]["proposed_default"] == 0x7f
    assert doc["capability_proposal"]["crypto_mask"] == 0x100
    assert doc["capability_proposal"]["proposed_known"] == 0x1ff

    errors = {row["code"] for row in doc["error_codes"]}
    ids = []
    assert len(MODULES) == len(doc["modules"])
    markdown = (ENTRY.parents[2] / "20o-b7-0-freeze.md").read_text(encoding="utf-8")
    assert sha(markdown.encode("utf-8")) == doc["contract_utf8_lf_sha256"]
    for module, (name, count) in zip(doc["modules"], MODULES.items(), strict=True):
        assert module["name"] == f"stdlib.{name}" and module["alias"] == f"std.{name}"
        assert module["registry_candidate"] == "planned"
        assert len(module["functions"]) == count
        for op in module["functions"]:
            parameters = ", ".join(f"{param['type']} {param['name']}" for param in op["parameters"])
            result = op["returns"]["type"]
            assert op["signature"] == f"{name}.{op['name']}({parameters}) -> {result}"
            assert f"`{op['signature']}`" in markdown
            assert op["limits"] and op["effects"] and op["validation_order"]
            assert all(param["ownership"] for param in op["parameters"]) and op["returns"]["ownership"]
            assert set(op["errors_in_order"]) <= errors
            assert op["capability_mask_proposal"] == sum({"crypto": 256, "clock": 2}[cap] for cap in op["capabilities"])
            ids.append(op["intrinsic_id"])
    assert ids == list(range(138, 160)) and doc["carrier_proposal"]["intrinsic_range"] == [ids[0], ids[-1]]
    assert all(f"`{item['code']}`" in markdown for item in doc["error_codes"] if not item["current"])


def check_evidence(doc):
    for file, expected in doc["evidence"].items():
        check_identity((ENTRY / file).read_bytes(), expected)
    candidates = read(ENTRY / "candidates.json")
    advisories = read(ENTRY / "advisories.json")
    log = read(ENTRY / "logs/probe.json")
    license_path = ENTRY / candidates["license_archive"]
    assert sha(license_path.read_bytes()) == candidates["license_archive_sha256"]
    with zipfile.ZipFile(license_path) as licenses:
        for package in candidates["packages"].values():
            for file in package["license_files"]:
                check_identity(licenses.read(file["path"]), file)
    with zipfile.ZipFile(ENTRY / log["raw"]["path"]) as archive:
        check_identity((ENTRY / log["raw"]["path"]).read_bytes(), log["raw"])
        assert set(archive.namelist()) == set(log["members"])
        for file, expected in log["members"].items():
            check_identity(archive.read(file), expected)
        for file, command in log["attempts"].items():
            for suffix, expected in command["streams"].items():
                check_identity(archive.read(file.removesuffix(".json") + "." + suffix), expected)
        for name, profile in candidates["profiles"].items():
            lock = (ENTRY / profile["lock"]).read_bytes()
            assert sha(lock) == profile["lock_sha256"] == advisories["lock_results"][name]["lock_sha256"]
            assert not advisories["lock_results"][name]["sparse_index_yanked"]
            locked = tomllib.loads(lock.decode("utf-8"))["package"]
            assert sorted(f"{p['name']}-{p['version']}" for p in locked if p.get("source")) == profile["locked_packages"]
            for pkg in (p for p in locked if p.get("source")):
                match = candidates["packages"][f"{pkg['name']}-{pkg['version']}"]
                assert pkg["checksum"] == match["sha256"]
                if name == "selected":
                    assert match["packaged_license_texts"] and match["license_files"]
            for file, expected in profile["source_files"].items():
                check_identity((ENTRY / file).read_bytes(), expected)
            for target in profile["targets"].values():
                assert set(target["features"]) <= set(profile["locked_packages"])
                assert log["attempts"][target["latest_success"]]["exit"] == 0
                metadata = json.loads(archive.read(target["metadata_receipt"]))
                packages = {p["id"]: p for p in metadata["packages"]}
                features = {
                    f"{pkg['name']}-{pkg['version']}": sorted(node["features"])
                    for node in metadata["resolve"]["nodes"]
                    if (pkg := packages[node["id"]])["source"]
                }
                assert features == target["features"]
            assert json.loads(archive.read(advisories["lock_results"][name]["raw"])) == advisories["lock_results"][name]["result"]

    assert set(candidates["candidates"]) == set(MODULES)
    assert all(2 <= len(rows) <= 3 for rows in candidates["candidates"].values())
    selected = candidates["profiles"]["selected"]
    assert selected["lock_sha256"] == doc["dependency_identity"]["lock_sha256"]
    assert not advisories["lock_results"]["selected"]["result"]["vulnerabilities"]["found"]
    assert advisories["native_vendor"]["blocking"][0]["disposition"] == "exclude"
    with zipfile.ZipFile(ENTRY / log["raw"]["path"]) as archive:
        for host in ("windows", "linux"):
            target = next(t for t in selected["targets"] if host in t)
            receipt = selected["targets"][target]["latest_success"]
            stdout = archive.read(receipt.removesuffix(".json") + ".stdout")
            assert b"nist_sha=3 rfc4231_hmac=3 rfc8439_aead=1 modified_tag_rejected=1" in stdout
            assert b"system_rng=ok" in stdout and b"tls13_client_hello=ok" in stdout


def check_vector_sources(vectors, sources):
    for module in ("hash", "hmac", "aead", "tls"):
        record = vectors[module]["upstream"]
        check_identity((sources / record["path"]).read_bytes(), record)
    database = read(ENTRY / "advisories.json")["rustsec_database"]["archive"]
    check_identity((sources / database["path"]).read_bytes(), database)
    with zipfile.ZipFile(sources / vectors["hash"]["upstream"]["path"]) as archive:
        for selector in vectors["hash"]["selectors"]:
            assert sha(archive.read(selector["member"])) == selector["member_sha256"]
    tls = (sources / vectors["tls"]["upstream"]["path"]).read_text(encoding="utf-8")
    transcript = tls[tls.index("3.  Simple 1-RTT Handshake\n"):]
    for row in vectors["tls"]["transcript"]:
        message = re.escape(row["message"])
        header = re.search(fr"^      {message} \((\d+) octets\): *(.*)$", transcript, re.M)
        continuation = transcript[header.end():].split("\n\n", 1)[0]
        data = bytes.fromhex(header[2] + continuation)
        assert int(header[1]) == row["bytes"]
        check_identity(data, row)


def check_vectors_and_tutorials(doc, sources):
    vectors = read(ENTRY / "vectors/sources.json")
    answer = ENTRY / vectors["known_answers"]["path"]
    check_identity(answer.read_bytes(), vectors["known_answers"])
    assert sha(answer.read_bytes()) == doc["vectors"]["known_answers_sha256"]
    assert vectors["tls"]["transcript"] == doc["vectors"]["tls_transcript"]
    if sources:
        check_vector_sources(vectors, sources)
    rows = list(csv.DictReader(answer.read_text(encoding="utf-8").splitlines(), delimiter="\t"))
    assert len(rows) == vectors["known_answers"]["rows"] == 7
    for row in rows:
        data = bytes.fromhex(row["input"])
        if row["kind"] == "hash":
            assert hashlib.new(row["algorithm"], data).hexdigest() == row["expected"]
        elif row["kind"] == "hmac":
            assert hmac.new(bytes.fromhex(row["key"]), data, row["algorithm"]).hexdigest() == row["expected"]
        else:
            assert row["kind"] == "aead" and len(bytes.fromhex(row["expected"])) == len(data) + 16

    tutorials = read(ENTRY / "tutorials.json")["tutorials"]
    assert {item["module"] for item in tutorials} == {f"stdlib.{m}" for m in MODULES}
    for row in tutorials:
        raw = (ENTRY / row["draft"]).read_bytes()
        text = raw.decode("utf-8")
        assert not raw.startswith(b"\xef\xbb\xbf") and b"\r" not in raw and raw.endswith(b"\n")
        assert all(line == line.rstrip() for line in text.splitlines())
        code = re.search(r"```xiao\n([\s\S]+?)```", text)[1]
        stdout = re.search(r"```text\n([\s\S]+?)```", text)[1].encode("utf-8")
        for spelling in ("std", "stdlib"):
            assert sha(code.replace("import std.", f"import {spelling}.").encode()) == row["code"][spelling]
        check_identity(stdout, row["stdout"])
        check_identity(b"", row["stderr"])
        assert row["exit"] == 0 and row["registry_candidate"] == "planned" and row["product_execution"] == "pending"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-dir", type=Path, help="optional directory of downloaded originals")
    args = parser.parse_args()
    freeze = ENTRY / "freeze.json"
    expected = (ENTRY / "freeze.sha256").read_text(encoding="ascii").split()[0]
    assert sha(freeze.read_bytes()) == expected
    doc = read(freeze)
    check_contract(doc)
    check_evidence(doc)
    check_vectors_and_tutorials(doc, args.source_dir)
    print(f"B7-0: 5 modules, 22 signatures, 3 locks, 5 UTF-8/LF tutorials; SHA-256 {expected}")


if __name__ == "__main__":
    main()
