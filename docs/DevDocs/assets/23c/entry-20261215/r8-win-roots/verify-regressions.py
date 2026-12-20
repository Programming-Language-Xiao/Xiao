"""Replay positive and tampered Windows roots receipts through REVIEW-22."""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True

from prepare import HERE, REPO, require, sha, unique_json, write_json
from probe import build_log_header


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


def change_core_metadata(root, count, **changes):
    path = root / "summary.json"
    summary = unique_json(path.read_bytes())
    build = next(item for item in summary["builds"] if item["roots"] == count)
    build.update(changes)
    for row in summary["records"]:
        if row["candidate_roots"] == count:
            row["candidate_core"].update({key.removeprefix("core_"): value for key, value in changes.items()})
    log = root / build["log"]
    raw = build_log_header(build) + log.read_bytes().partition(b"\n")[2]
    log.write_bytes(raw)
    summary["artifacts"][log.name] = sha(raw)
    write_json(path, summary)


def change_hit_mtime(root, offset):
    def change(summary):
        miss, hit, reject = summary["records"]
        mtime = miss["after"]["exe_mtime_ns"] + offset
        for state in (hit["after"], reject["before"], reject["after"]):
            state["exe_mtime_ns"] = mtime

    update_json(root, "summary.json", change)


def exceed_process_peaks(root):
    def change(summary):
        resources = summary["records"][2]["resources"]
        resources["tree_sampled_peak_bytes"] = 1 + sum(
            proc.get("peak_working_set_bytes", 0) for proc in resources["processes"])

    update_json(root, "summary.json", change)


def change_process_peak(root):
    def change(summary):
        summary["records"][2]["resources"]["processes"][0]["peak_working_set_bytes"] += 1

    update_json(root, "summary.json", change)


def change_both_rustc_paths(root):
    def change(summary):
        warmup = summary["warmup"]
        argv = warmup["rustc-native-static-libs"]["argv"]
        rustc = r"D:\Temp\other-toolchain\rustc.exe"
        warmup["rustc"]["argv"] = warmup["rustc"]["argv"].replace(argv[0], rustc)
        argv[0] = rustc

    update_json(root, "summary.json", change)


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
        ("C69-wrong-cargo-source", lambda d: update_bytes(d, "windows-core-65-build.log",
         lambda b: b.replace(br"\source\core\rust\crates", br"\wrong-source\core\rust\crates")),
         "Cargo source path differs"),
        ("C69-conflicting-cargo-exit", lambda d: update_bytes(d, "windows-core-65-build.log",
         lambda b: re.sub(rb"(?m)^([ \t]*Finished )", rb"cargo_exit 17\n\1", b, count=1)),
         "Cargo exit records differ"),
        ("C70-equal-hit-exe-mtime", lambda d: change_hit_mtime(d, 0), "hit EXE mtime must advance"),
        ("C70-earlier-hit-exe-mtime", lambda d: change_hit_mtime(d, -1), "hit EXE mtime must advance"),
        ("C71-tree-peak-over-process-sum", exceed_process_peaks, "tree sampled peak exceeds sum of process peaks"),
        ("C72-rustc-version-command", lambda d: update_json(d, "summary.json",
         lambda s: s["warmup"]["rustc"].update(argv="not a command")), "warmup rustc version command differs"),
        ("C72-native-program-name", lambda d: update_json(d, "summary.json",
         lambda s: s["warmup"]["rustc-native-static-libs"]["argv"].__setitem__(0, "not-an-executable")),
         "warmup rustc executable differs"),
        ("C72-native-rustc-path", lambda d: update_json(d, "summary.json",
         lambda s: s["warmup"]["rustc-native-static-libs"]["argv"].__setitem__(0, r"D:\Temp\other-toolchain\rustc.exe")),
         "warmup rustc version command differs"),
        ("C72-native-version-marker", lambda d: update_json(d, "summary.json",
         lambda s: s["warmup"]["rustc-native-static-libs"].update(version="not-run")),
         "warmup rustc native-static-libs marker differs"),
    ]
    return cases


def strip_publication(root):
    remove_file(root, "validation.json")
    for name in ("README.md", "commands.md"):
        (root / name).unlink()
        update_json(root, "summary.json", lambda value: value["supporting_artifacts"].pop(name))


def change_warmup_time(root):
    def change(summary):
        rustc = summary["warmup"]["rustc"]
        rustc["elapsed_seconds"] = round(rustc["elapsed_seconds"] + 0.1, 3)

    update_json(root, "summary.json", change)


def same_path_raw_capture(root, change=None):
    strip_publication(root)
    change_warmup_time(root)
    if change is not None:
        change(root)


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
            ("C68-readme-reindexed", lambda d: update_bytes(d, "README.md", lambda b: b"[missing](missing.md)\n"),
             "README.md: differs from the running trusted checkout"),
            ("C68-commands-reindexed", lambda d: update_bytes(d, "commands.md", lambda b: b"exit 9\n"),
             "commands.md: differs from the running trusted checkout"),
            ("C69-65-core-sha-and-size", lambda d: change_core_metadata(d, 65, core_sha256="1" * 64, core_bytes=1),
             "roots-65 archived core SHA-256 and size differs"),
            ("C69-65-core-sha", lambda d: change_core_metadata(d, 65, core_sha256="1" * 64),
             "roots-65 archived core SHA-256 and size differs"),
            ("C69-64-core-size", lambda d: change_core_metadata(d, 64, core_bytes=1),
             "roots-64 archived core SHA-256 and size differs"),
            ("C69-archived-log-body", lambda d: update_bytes(d, "windows-core-64-build.log",
             lambda b: b.replace(b"Thread model: posix", b"Thread model: fabricated")),
             "roots-64: build log differs from the Git archive"),
            ("C71-archived-process-peak", change_process_peak, "roots-65 archived resource sampling differs"),
            ("C72-archived-rustc-path-replaced", change_both_rustc_paths, "archived toolchain warmup differs"),
            ("C73-published-warmup-changed", change_warmup_time, "archived toolchain warmup differs"),
            ("C73-published-with-raw-flag", None, "artifact index set differs", "--raw-capture"),
            ("C73-original-raw-format", strip_publication, None, "--raw-capture"),
            ("C73-same-path-new-warmup", same_path_raw_capture, None, "--raw-capture"),
            ("C73-raw-untrusted-script", lambda d: same_path_raw_capture(d, lambda r:
             update_bytes(r, "prepare.py", lambda b: b + b"# altered\n")),
             "prepare.py: differs from the running trusted checkout", "--raw-capture"),
            ("C73-raw-script-digest", lambda d: same_path_raw_capture(d, lambda r:
             update_json(r, "summary.json", lambda s: s["supporting_artifacts"].update({"prepare.py": "0" * 64}))),
             "prepare.py: digest differs", "--raw-capture"),
            ("C73-raw-identity", lambda d: same_path_raw_capture(d, lambda r:
             update_json(r, "roots-64-hit.identity.json", lambda s: s.update(source_sha256="0" * 64))),
             "embedded/preserved identity bytes differ", "--raw-capture"),
        ]
    work_parent = "D:/Temp" if os.name == "nt" else None
    with tempfile.TemporaryDirectory(prefix="xiao-r8-roots-regressions-", dir=work_parent) as scratch:
        for name, mutate, expected, *flags in cases:
            target = Path(scratch) / name
            shutil.copytree(root, target)
            if mutate:
                mutate(target)
            argv = [sys.executable, "-B"]
            if name == "optimized-python":
                argv.append("-O")
            argv += [str(HERE / "verify.py"), "--receipt", str(target), "--offline-only", *flags]
            if not publication:
                argv.append("--raw-capture")
            if os.name != "nt":
                argv.append("--skip-git-status")
            result = subprocess.run(argv, cwd=REPO, encoding="utf-8", errors="replace", capture_output=True, timeout=90)
            if expected is None:
                require(result.returncode == 0 and unique_json(result.stdout)["offline"]["status"] == "ok",
                        f"{name}: expected offline success: {result.stderr}")
            else:
                require(result.returncode == 1 and not result.stdout and expected in result.stderr,
                        f"{name}: exit {result.returncode}, expected {expected!r}: {result.stderr}")
            print(f"{name}: exit {result.returncode}", flush=True)
    print(f"{len(cases)} cases met their expected results")


if __name__ == "__main__":
    main()
