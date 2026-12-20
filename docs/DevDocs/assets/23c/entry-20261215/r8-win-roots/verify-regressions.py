"""Replay positive and tampered copies of the Windows roots receipt."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True

from prepare import HERE, REPO, require, sha, unique_json, write_json


def update_json(root, name, change, reseal=True):
    path = root / name
    value = unique_json(path.read_bytes())
    change(value)
    write_json(path, value)
    if name != "summary.json" and reseal:
        seal(root, name)


def seal(root, name):
    def update(summary):
        index = "artifacts" if name in summary["artifacts"] else "supporting_artifacts"
        summary[index][name] = sha((root / name).read_bytes())

    update_json(root, "summary.json", update)


def update_bytes(root, name, change, reseal=True):
    path = root / name
    original = path.read_bytes()
    modified = change(original)
    require(original != modified, f"mutation did not change {name}")
    path.write_bytes(modified)
    if reseal:
        seal(root, name)


def cli_response(root, case, change):
    name = f"{case}.stdout.log"
    update_bytes(root, name, lambda data: (json.dumps(change(unique_json(data)), ensure_ascii=False) + "\n").encode())


def remove_file(root, name):
    (root / name).unlink()
    update_json(root, "summary.json", lambda summary: summary["artifacts"].pop(name))


def swap_case_ids(root):
    cases = ("roots-64", "roots-64-hit")
    data = unique_json((root / "summary.json").read_bytes())
    ids = [record["request_id"] for record in data["records"][:2]]
    for case, token in zip(cases, reversed(ids)):
        cli_response(root, case, lambda value: value | {"request_id": token})

    def replace_ids(summary):
        for row, token in zip(summary["records"][:2], reversed(ids)):
            row["request_id"] = token
            row["environment"]["XIAO_R8_WIN_ROOTS_REQUEST_ID"] = token

    update_json(root, "summary.json", replace_ids)


def swap_build_cores(root):
    def swap(summary):
        for key in ("core_sha256", "core_bytes"):
            first, second = summary["builds"]
            first[key], second[key] = second[key], first[key]

    update_json(root, "summary.json", swap)


def change_protected_exe(root):
    def change(summary):
        summary["records"][2]["after"]["exe_mtime_ns"] += 1

    update_json(root, "summary.json", change)


def change_protected_cache(root):
    def change(summary):
        files = summary["records"][2]["after"]["cache_files"]
        next(iter(files.values()))["mtime_ns"] += 1

    update_json(root, "summary.json", change)


def change_sampled_image(root):
    def change(summary):
        rejection = summary["records"][2]
        for row in rejection["resources"]["processes"]:
            if row["exe"].lower() == "xiao-core.exe":
                row["image"] = row["image"].replace("roots-65", "roots-64")

    update_json(root, "summary.json", change)


def report_guard_trace(root):
    update_json(root, "summary.json", lambda value: value["guard"].update(path_trace="ok"))


def fake_toolchain(root):
    update_bytes(root, "windows-core-65-build.log",
                 lambda raw: raw.replace(b"VCToolsVersion=14.52.37025", b"VCToolsVersion=14.52.99999"))


def tests():
    candidate64 = "candidate-windows-64.json"
    candidate65 = "candidate-windows-65.json"
    hit = "roots-64-hit"
    rejection = "roots-65"
    cases = [
        ("valid-copy", None, None),
        ("optimized-python", None, "verification requires Python without optimization"),
        ("archive-resealed", lambda d: update_json(d, "summary.json", lambda s: s["archive"].update(sha256="0" * 64)), "Git archive differs"),
        ("changed-candidate", lambda d: update_json(d, candidate64, lambda s: s.update(llvm="0.0.0")), "candidate manifest bytes differ"),
        ("candidate-spacing", lambda d: update_bytes(d, candidate64, lambda b: b.replace(b"{\n", b"{ \n", 1)), "candidate manifest bytes differ"),
        ("candidate-duplicate-key", lambda d: update_bytes(d, candidate65, lambda b: b.replace(b'"schema_version": 1,', b'"schema_version": 1, "schema_version": 1,')), "candidate manifest bytes differ"),
        ("candidate-root-order", lambda d: update_json(d, candidate64, lambda s: s["link_directories"].reverse()), "candidate manifest bytes differ"),
        ("candidate-root-count", lambda d: update_json(d, candidate65, lambda s: s["link_directories"].pop()), "candidate manifest bytes differ"),
        ("build-toolchain", fake_toolchain, "toolchain differs"),
        ("build-cores-swapped", swap_build_cores, "build log header differs"),
        ("build-command-resealed", lambda d: update_bytes(d, "build-command-65.txt", lambda b: b.replace(b"CARGO_BUILD_JOBS=2", b"CARGO_BUILD_JOBS=4")), "build command differs"),
        ("log-reassigned-with-request-ids", swap_case_ids, "cwd or request ID differs"),
        ("wrong-rejection-phase", lambda d: cli_response(d, rejection, lambda s: s | {"error": s["error"] | {"phase": "identity-directory-depth"}}), "CLI rejection differs"),
        ("wrong-rejection-exit", lambda d: cli_response(d, rejection, lambda s: s | {"exit_code": 70}), "CLI rejection differs"),
        ("duplicate-cli-key", lambda d: update_bytes(d, f"{rejection}.stdout.log", lambda b: b.replace(b'"exit_code":2', b'"exit_code":2,"exit_code":2')), "duplicate JSON key: exit_code"),
        ("misleading-success-token", lambda d: update_bytes(d, f"{hit}.stdout.log", lambda b: b.replace(b"true", b"false", 1)), "CLI publication token differs"),
        ("nonempty-cli-stderr", lambda d: update_bytes(d, f"{rejection}.stderr.log", lambda b: b"error\n"), "expected one JSON stdout line and empty stderr"),
        ("stale-exe-output", lambda d: update_bytes(d, f"{rejection}.run.stdout.log", lambda b: b"9\n"), "program stdout/stderr differs"),
        ("identity-resealed", lambda d: update_json(d, f"{hit}.identity.json", lambda s: s.update(source_sha256="0" * 64)), "embedded/preserved identity bytes differ"),
        ("retained-exe-resealed", lambda d: update_bytes(d, "artifact-64.exe.gz.b64", lambda b: b"AAAA\n"), "Not a gzipped file"),
        ("successful-cache-resealed", lambda d: update_json(d, "roots-64.success.json", lambda s: s.update(exe_sha256="0" * 64)), "cache success.json bytes differ"),
        ("old-exe-mtime", change_protected_exe, "rejection EXE/cache byte and mtime preservation"),
        ("old-cache-mtime", change_protected_cache, "rejection EXE/cache byte and mtime preservation"),
        ("rejection-ir-residue", lambda d: update_json(d, "summary.json", lambda s: s["records"][2]["after"]["ir_and_staging"].append("tmp/residue.bc")), "IR or staging residue"),
        ("wrong-core-image", change_sampled_image, "recorded core image differs"),
        ("fixture-nonempty", lambda d: update_json(d, f"{rejection}.fixture.json", lambda s: s["before"][0]["entries"].append({"name": "extra", "bytes": 0})), "empty fixtures differs"),
        ("fixed-entry-renamed", lambda d: update_json(d, "fixed-roots.json", lambda s: s[0]["entries"][0].update(name="phantom.lib")), "historical fixed-root inventory differs"),
        ("invented-path-trace", report_guard_trace, "guard evidence differs"),
        ("cleanup-resealed", lambda d: update_json(d, "cleanup.json", lambda s: s["paths"]["isolated_target"].update(removed=False)), "cleanup receipt differs"),
        ("missing-log-with-index-removed", lambda d: remove_file(d, f"{rejection}.stderr.log"), "artifact index set differs"),
        ("unindexed-extra-log", lambda d: (d / "extra.log").write_bytes(b"extra\n"), "unexpected or missing receipt file"),
        ("crlf-log", lambda d: update_bytes(d, "roots-64.run.stdout.log", lambda b: b"1\r\n"), "size or line endings differ"),
        ("too-large-log", lambda d: update_bytes(d, "roots-64.run.stdout.log", lambda b: b"x" * (1024 * 1024)), "evidence file must be smaller than 1 MiB"),
        ("summary-duplicate-key", lambda d: update_bytes(d, "summary.json", lambda b: b.replace(b'"schema_version": 2,', b'"schema_version": 2, "schema_version": 2,'), reseal=False), "duplicate JSON key: schema_version"),
        ("root-receipt-demoted-to-format-1", lambda d: update_json(d, "summary.json", lambda s: s.update(schema_version=1)), "schema, batch, head, branch or completion differs"),
        ("trusted-script-resealed", lambda d: update_bytes(d, "prepare.py", lambda b: b + b"# altered\n"), "differs from the running trusted checkout"),
    ]
    return cases


def strip_publication(root):
    remove_file(root, "validation.json")
    for name in ("README.md", "commands.md"):
        (root / name).unlink()
        update_json(root, "summary.json", lambda value: value["supporting_artifacts"].pop(name))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    args = parser.parse_args()
    require(__debug__, "regressions require Python without optimization")
    root = args.receipt.resolve(strict=True)
    cases = tests()
    publication = (root / "validation.json").is_file()
    if publication:
        cases += [
            ("validation-output-resealed", lambda d: update_json(d, "validation.json",
             lambda s: s["commands"]["check:docs"].update(stdout="fake pass\n")), "validation output"),
            ("missing-validation", lambda d: remove_file(d, "validation.json"), "artifact index set differs"),
            ("publication-stripped-to-raw", strip_publication, "artifact index set differs"),
        ]
    work_parent = "D:/Temp" if os.name == "nt" else None
    with tempfile.TemporaryDirectory(prefix="xiao-r8-roots-regressions-", dir=work_parent) as scratch:
        for name, mutate, expected in cases:
            target = Path(scratch) / name
            shutil.copytree(root, target)
            if mutate:
                mutate(target)
            argv = [sys.executable, "-B"]
            if name == "optimized-python":
                argv.append("-O")
            argv += [str(HERE / "verify.py"), "--receipt", str(target), "--offline-only"]
            if not publication:
                argv.append("--raw-capture")
            if os.name != "nt":
                argv.append("--skip-git-status")
            result = subprocess.run(argv, cwd=REPO, encoding="utf-8", errors="replace", capture_output=True, timeout=90)
            if expected is None:
                require(result.returncode == 0 and unique_json(result.stdout)["offline"]["status"] == "ok",
                        f"{name}: expected offline success: {result.stderr}")
            else:
                require(result.returncode == 1 and expected in result.stderr,
                        f"{name}: exit {result.returncode}, expected {expected!r}: {result.stderr}")
            print(f"{name}: exit {result.returncode}", flush=True)
    print(f"{len(cases)} cases met their expected results")


if __name__ == "__main__":
    main()
