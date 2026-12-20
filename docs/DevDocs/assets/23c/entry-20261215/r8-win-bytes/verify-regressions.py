"""Replay valid captures and reindexed counterexamples through the byte verifier."""

import argparse
from contextlib import redirect_stdout
import copy
from io import StringIO
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from unittest.mock import patch
from uuid import uuid4

sys.dont_write_bytecode = True

import verify
import prepare as bytes_prepare
import probe as bytes_probe
from prepare import HERE, REPO, prior, require, sha, unique_json
from probe import ARTIFACT, BUILD_COMMAND, BUILD_LOG, BYTE_LIMIT, CANDIDATE, CASES, SUPPORT, build_log_header

WRITE_EXCEPTIONS = (ValueError, RuntimeError, OSError, KeyError, IndexError, TypeError, EOFError, subprocess.SubprocessError)


def write_json(path, value):
    prior.write_json(path, value)


def reseal(root, name):
    if name == "summary.json":
        return
    summary = unique_json((root / "summary.json").read_bytes())
    index = "artifacts" if name in summary["artifacts"] else "supporting_artifacts"
    summary[index][name] = sha((root / name).read_bytes())
    write_json(root / "summary.json", summary)


def change(root, name, path, value):
    record = unique_json((root / name).read_bytes())
    cursor = record
    for key in path[:-1]:
        cursor = cursor[key]
    cursor[path[-1]] = copy.deepcopy(value)
    if name.endswith(".stdout.log"):
        (root / name).write_bytes(json.dumps(record, ensure_ascii=False, separators=(",", ":")).encode() + b"\n")
    else:
        write_json(root / name, record)
    reseal(root, name)


def mutation(name, path, value):
    return lambda root: change(root, name, path, value)


def change_bytes(root, name, update):
    path = root / name
    original = path.read_bytes()
    modified = update(original)
    require(modified != original, f"{name}: ineffective mutation")
    path.write_bytes(modified)
    reseal(root, name)


def both_fixture(root, case, index, field, value):
    for side in ("before", "after"):
        change(root, f"{case}.fixture.json", (side, index, field), value)


def remove_file(root, name):
    (root / name).unlink()
    summary = unique_json((root / "summary.json").read_bytes())
    index = "artifacts" if name in summary["artifacts"] else "supporting_artifacts"
    summary[index].pop(name)
    write_json(root / "summary.json", summary)


def change_build_log(root, old, new):
    change_bytes(root, BUILD_LOG, lambda data: data.replace(old, new, 1))


def coherent_build_change(root, **changes):
    summary = unique_json((root / "summary.json").read_bytes())
    build = summary["build"]
    if not changes:
        changes = {"core_bytes": build["core_bytes"] + 512}
    build.update(changes)
    candidate_changes = {key.removeprefix("core_"): value for key, value in changes.items() if key.startswith("core_")}
    for row in summary["records"]:
        row["candidate_core"].update(candidate_changes)
    write_json(root / "summary.json", summary)
    change_bytes(root, BUILD_LOG, lambda data: build_log_header(build) + data.partition(b"\n")[2])


def change_cargo_completion_time(root, duration):
    change_build_log(root, b"target(s) in 14m 14s\n", b"target(s) in " + duration + b"\n")


def short_cargo_build(root):
    coherent_build_change(root, elapsed_seconds=6.5)
    change_cargo_completion_time(root, b"0.60s")


def drop_build_log_line(root, suffix):
    change_bytes(root, BUILD_LOG, lambda raw: b"".join(
        line for line in raw.splitlines(keepends=True) if not line.rstrip(b"\n").endswith(suffix)))


def io_counter(root):
    summary = unique_json((root / "summary.json").read_bytes())
    resources = summary["records"][2]["resources"]
    core = next(row for row in resources["processes"] if row["exe"].lower() == "xiao-core.exe")
    core["read_transfer_bytes"] = BYTE_LIMIT - 1
    resources["observed_read_transfer_bytes"] = sum(row.get("read_transfer_bytes", 0) for row in resources["processes"])
    write_json(root / "summary.json", summary)


def process_peak(root):
    summary = unique_json((root / "summary.json").read_bytes())
    resources = summary["records"][0]["resources"]
    resources["tree_sampled_peak_bytes"] = sum(row.get("peak_working_set_bytes", 0) for row in resources["processes"]) + 1
    write_json(root / "summary.json", summary)


def swap_ids(root):
    summary = unique_json((root / "summary.json").read_bytes())
    ids = [row["request_id"] for row in summary["records"][:2]]
    for row, request in zip(summary["records"][:2], reversed(ids)):
        row["request_id"] = request
        row["environment"][verify.REQUEST_ENV] = request
        change(root, row["case"] + ".stdout.log", ("request_id",), request)
    # change() refreshed the indexes. Preserve those refreshed digests.
    current = unique_json((root / "summary.json").read_bytes())
    summary["artifacts"] = current["artifacts"]
    write_json(root / "summary.json", summary)


def wrong_case_order(root):
    summary = unique_json((root / "summary.json").read_bytes())
    summary["records"][0], summary["records"][1] = summary["records"][1], summary["records"][0]
    write_json(root / "summary.json", summary)


def stray_file(root):
    (root / "extra.log").write_bytes(b"unbound\n")


def indexed_stray_file(root):
    stray_file(root)
    change(root, "summary.json", ("artifacts", "extra.log"), sha(b"unbound\n"))


def cleanup_flag(root):
    change(root, "cleanup.json", ("removed",), False)
    change(root, "summary.json", ("cleanup", "removed"), False)


def zero_hit_mtime(root):
    summary = unique_json((root / "summary.json").read_bytes())
    mtime = summary["records"][0]["after"]["exe_mtime_ns"]
    for row in summary["records"][1:]:
        row["after"]["exe_mtime_ns"] = mtime
        row["before"]["exe_mtime_ns"] = mtime
    write_json(root / "summary.json", summary)


def swap_tail(root):
    for case in CASES[2:]:
        for side in ("before", "after"):
            record = unique_json((root / f"{case}.fixture.json").read_bytes())
            change(root, f"{case}.fixture.json", (side,), list(reversed(record[side])))


def tests(summary):
    key = summary["records"][0]["identity_sha256"]
    resource = summary["records"][0]["resources"]
    core_index = next(i for i, row in enumerate(resource["processes"]) if row["exe"].lower() == "xiao-core.exe")
    bun_index = next(i for i, row in enumerate(resource["processes"]) if row["pid"] == resource["bun_pid"])
    result = [
        ("duplicate-json", lambda root: change_bytes(root, "summary.json",
             lambda raw: raw.replace(b'"schema_version": 2', b'"schema_version": 2, "schema_version": 2', 1)), "duplicate JSON key"),
        ("head", mutation("summary.json", ("head",), "0" * 40), "HEAD"),
        ("schema-format1", mutation("summary.json", ("schema_version",), 1), "schema"),
        ("incomplete", mutation("summary.json", ("complete",), False), "completion"),
        ("wrong-platform", mutation("summary.json", ("platform_family",), "darwin-aarch64"), "environment"),
        ("source", mutation("summary.json", ("source_sha256",), "0" * 64), "fixed input"),
        ("runtime", mutation("summary.json", ("runtime_sha256",), "0" * 64), "fixed input"),
        ("limit", mutation("summary.json", ("limits", "bytes"), BYTE_LIMIT + 1), "limits"),
        ("unbound-log", stray_file, "receipt file set"),
        ("indexed-extra-log", indexed_stray_file, "artifact index set"),
        ("missing-artifact", lambda root: remove_file(root, ARTIFACT), "artifact index set"),
        ("missing-locked-control", lambda root: remove_file(root, "bytes-over-locked.fixture.json"), "artifact index set"),
        ("crlf", lambda root: change_bytes(root, "bytes-over.stdout.log", lambda data: data.replace(b"\n", b"\r\n")), "line endings"),
        ("one-mib", lambda root: change_bytes(root, "bytes-over.stdout.log", lambda _: b"x" * prior.EVIDENCE_LIMIT), "smaller than 1 MiB"),
        ("candidate-format", lambda root: change_bytes(root, CANDIDATE, lambda raw: b" " + raw), "candidate manifest bytes"),
        ("candidate-precedence", lambda root: change(root, CANDIDATE, ("link_directories",),
             list(reversed(unique_json((root / CANDIDATE).read_bytes())["link_directories"]))), "candidate manifest bytes"),
        ("candidate-tool", mutation(CANDIDATE, ("files", 0, "sha256"), "0" * 64), "candidate manifest bytes"),
        ("archive-digest", mutation("summary.json", ("archive", "sha256"), "0" * 64), "Git archive"),
        ("snapshot-count", mutation("summary.json", ("build", "snapshot_files_checked"), 893), "candidate build"),
        ("cargo-launch", mutation("summary.json", ("build", "command", 2), "/k"), "Cargo launcher"),
        ("cargo-arguments", mutation("summary.json", ("build", "argv", 3), "--frozen"), "candidate build"),
        ("shared-target", mutation("summary.json", ("build", "target_mode"), "shared"), "candidate build"),
        ("cargo-command", lambda root: change_bytes(root, BUILD_COMMAND, lambda raw: raw.replace(b"-j 2", b"-j 4")), "Cargo command bytes"),
        ("cargo-sdk", lambda root: change_build_log(root, b"VCToolsVersion=14.52.37025", b"VCToolsVersion=14.00.00000"), "Cargo toolchain"),
        ("cargo-source", lambda root: change_build_log(root, b"source\\core\\rust\\crates\\xiao-driver",
             b"source\\core\\rust\\crates\\xiao-unknown"), "Cargo source path"),
        ("cargo-trailing-output", lambda root: change_bytes(root, BUILD_LOG, lambda raw: raw + b"cargo_exit 0\n"), "Cargo exit"),
        ("coherent-core-size", coherent_build_change, "trusted capture digest"),
        ("fixed-inventory", mutation("fixed-roots.json", (0, "entries", 0, "bytes"), 1), "historical fixed-root"),
        ("fixed-totals", mutation("summary.json", ("fixed_totals", "bytes"), 955074141), "fixed totals"),
        ("material", mutation("summary.json", ("materials_sha256", next(iter(summary["materials_sha256"]))), "0" * 64), "fixed-material digests"),
        ("read-source", mutation("summary.json", ("read_evidence", "block_bytes"), 32768), "read-source"),
        ("warmup-version", mutation("summary.json", ("warmup", "clang", "stdout"), "clang version 0.0.0\n"), "warmup version"),
        ("warmup-rust-argument", mutation("summary.json", ("warmup", "rustc-native-static-libs", "argv", 2), "--version"), "native-static-libs full command"),
        ("warmup-rust-path", mutation("summary.json", ("warmup", "rustc-native-static-libs", "argv", 0), "D:\\different\\rustc.exe"), "rustc version command"),
        ("warmup-marker", mutation("summary.json", ("warmup", "rustc-native-static-libs", "stderr"), ""), "marker"),
        ("warmup-clang-compile", mutation("summary.json", ("warmup", "clang-probe-compile", "argv", 4), "c++"), "full command"),
        ("warmup-clang-link", mutation("summary.json", ("warmup", "clang-probe-link", "cwd"), "D:/wrong"), "cwd"),
        ("warmup-zero-time", mutation("summary.json", ("warmup", "rustc", "elapsed_seconds"), 0), "warmup timing"),
        ("exact-size-off-by-one", lambda root: both_fixture(root, "bytes-exact", 0, "bytes", verify.EXACT + 1), "sparse metadata"),
        ("sparse-allocated", lambda root: both_fixture(root, "bytes-over", 0, "allocation_bytes", 4096), "sparse metadata"),
        ("sparse-attribute", lambda root: both_fixture(root, "bytes-over", 0, "attributes", 32), "sparse metadata"),
        ("tail-size", lambda root: both_fixture(root, "bytes-over", 1, "bytes", 2), "tail metadata"),
        ("tail-before-sparse", swap_tail, "fixture order"),
        ("fixture-root", mutation("bytes-over.fixture.json", ("root",), "D:/wrong"), "fixture root"),
        ("lock-offset", mutation("bytes-over-locked.fixture.json", ("lock", "offset"), 0), "last-byte lock"),
        ("lock-failed-witness", mutation("bytes-over-locked.fixture.json", ("lock", "while_locked", "winerror"), 5), "last-byte lock"),
        ("lock-not-released", mutation("bytes-over-locked.fixture.json", ("lock", "after_unlock", "ok"), False), "last-byte lock"),
        ("lock-neighbour", mutation("bytes-over-locked.fixture.json", ("lock", "preceding_byte", "read_bytes"), 0), "last-byte lock"),
        ("fixture-mutated", mutation("bytes-exact.fixture.json", ("after", 0, "mtime_ns"), 1), "before/after fixture"),
        ("case-order", wrong_case_order, "case set or order"),
        ("request-swap", swap_ids, "request ID"),
        ("stdout-phase", mutation("bytes-over.stdout.log", ("error", "phase"), "build-time"), "CLI rejection"),
        ("stdout-locked-code", mutation("bytes-over-locked.stdout.log", ("error", "code"), "X11-CLI-OBF-007"), "CLI rejection"),
        ("stderr", lambda root: change_bytes(root, "bytes-over.stderr.log", lambda _: b"unexpected\n"), "empty stderr"),
        ("row-stage", mutation("summary.json", ("records", 2, "stage"), "identity-input-read"), "rejection"),
        ("extra-cli-argument", mutation("summary.json", ("records", 0, "argv", 0), "D:\\different\\bun.exe"), "Bun argv"),
        ("core-image", mutation("summary.json", ("records", 0, "resources", "processes", core_index, "image"), "D:\\wrong\\xiao-core.exe"), "core image"),
        ("bun-missing", mutation("summary.json", ("records", 0, "resources", "processes", bun_index, "exe"), "other.exe"), "Bun process missing"),
        ("sample-count", mutation("summary.json", ("records", 0, "resources", "samples"), 0), "invalid measurement"),
        ("process-io-sum", mutation("summary.json", ("records", 0, "resources", "observed_read_transfer_bytes"), 1), "process I/O sum"),
        ("core-io-too-small", io_counter, "core read witness"),
        ("tree-peak", process_peak, "tree sampled peak"),
        ("identity-file", lambda root: change_bytes(root, "bytes-exact.identity.json", lambda raw: raw + b"\n"), "EXE/identity"),
        ("exe-run-argument", mutation("summary.json", ("records", 2, "run", "argv"), ["D:\\wrong.exe"]), "executable run"),
        ("exe-run-output", lambda root: change_bytes(root, "bytes-over.run.stdout.log", lambda _: b"2\n"), "executable stdout"),
        ("cache-record", mutation("bytes-exact.success.json", ("success",), False), "cache bytes"),
        ("cache-length", mutation("summary.json", ("records", 0, "after", "cache_files", f"{key}/artifact", "bytes"), 1), "cache metadata"),
        ("cache-rejection-mtime", mutation("summary.json", ("records", 2, "after", "cache_files", f"{key}/artifact", "mtime_ns"), 1), "over protection"),
        ("hit-mtime", zero_hit_mtime, "EXE mtime must advance"),
        ("ir-residue", mutation("summary.json", ("records", 2, "after", "ir_and_staging"), ["tmp/left.ll"]), "post-state"),
        ("protected-identity", mutation("summary.json", ("records", 2, "protected_identity_sha256"), "0" * 64), "rejection protection"),
        ("cleanup-flag", cleanup_flag, "cleanup receipt"),
        ("cleanup-path", mutation("cleanup.json", ("paths", "target", "path"), "D:/wrong"), "cleanup receipt"),
        ("not-run", mutation("summary.json", ("not_run", "path-specific-windows-kernel-trace"), "passed"), "not_run"),
        ("publication-warmup-time", mutation("summary.json", ("warmup", "rustc", "elapsed_seconds"),
             summary["warmup"]["rustc"]["elapsed_seconds"] + 0.1), "trusted capture digest"),
    ]
    for name in ("README.md", "commands.md", "verify.py", "verify-regressions.py", "probe.py", "request-id.ts"):
        result.append((f"trusted-{name}", lambda root, name=name: change_bytes(root, name, lambda raw: raw + b"\n"),
                       "trusted checkout"))
    result.extend((
        ("C78-wrong-no-index-exit", mutation("validation.json", ("commands", "new-evidence-diff-check", "exit"), 0),
         "new-evidence-diff-check gate differs"),
        ("C79-tail-allocation-claim", mutation("summary.json", ("fixture_size_measurement", "allocation_bytes"),
         "z-tail.bin used exactly 1 B of NTFS allocation."), "fixture size measurement differs"),
    ))
    return result


def raw_cli_tests():
    msvc = b"\\VC\\Tools\\MSVC\\14.52.37025\\bin\\Hostx64\\x64\\"
    return [
        ("C75-one-byte-core", lambda d: coherent_build_change(d, core_bytes=1), "candidate core size cannot hold"),
        ("C75-known-core-size", coherent_build_change, "known core metadata differs"),
        ("C75-x86-core", lambda d: coherent_build_change(d, core_machine=0x14c), "candidate build differs"),
        ("C75-missing-embedded-manifest", lambda d: coherent_build_change(d, embedded_manifest_matches=False),
         "candidate build differs"),
        ("C75-missing-vcvars", lambda d: drop_build_log_line(d, b"[vcvarsall.bat] Environment initialized for: 'x64'"),
         "Cargo vcvars x64 initialization differs"),
        ("C75-missing-msvc-link", lambda d: drop_build_log_line(d, msvc + b"link.exe"), "Cargo MSVC link.exe path differs"),
        ("C75-missing-msvc-cl", lambda d: drop_build_log_line(d, msvc + b"cl.exe"), "Cargo MSVC cl.exe path differs"),
        ("C75-wrong-cargo-target", lambda d: change_build_log(d, b"Cargo target: ", b"Wrong Cargo target: "),
         "Cargo target or host differs"),
        ("C76-excess-samples", mutation("summary.json", ("records", 0, "resources", "samples"), 1_000_000),
         "sample count exceeds elapsed time and sleep interval"),
        ("C80-cargo-wall-too-short", lambda d: coherent_build_change(d, elapsed_seconds=0.001),
         "Cargo wall time differs from completion duration"),
        ("C80-cargo-wall-too-long", lambda d: coherent_build_change(d, elapsed_seconds=2401.0),
         "Cargo wall time must be positive and at most 2400 s"),
        ("C80-malformed-cargo-time", lambda d: change_cargo_completion_time(d, b"not-a-duration"),
         "Cargo completion duration format differs"),
        ("C80-cargo-seconds-overflow", lambda d: change_cargo_completion_time(d, b"14m 60s"),
         "Cargo completion duration format differs"),
        ("C80-cargo-time-beyond-timeout", lambda d: change_cargo_completion_time(d, b"40m 1s"),
         "Cargo completion duration out of range"),
        ("C80-zero-cargo-time", lambda d: change_cargo_completion_time(d, b"0.00s"),
         "Cargo completion duration out of range"),
        ("C80-seconds-only-cargo-time", short_cargo_build, None),
        ("C81-past-old-wrapper-limit", lambda d: coherent_build_change(d, elapsed_seconds=885.002), None),
        ("C81-slow-wrapper", lambda d: coherent_build_change(d, elapsed_seconds=889.891), None),
        ("C81-900-second-build", lambda d: coherent_build_change(d, elapsed_seconds=900.0), None),
        ("C81-wall-time-limit", lambda d: coherent_build_change(d, elapsed_seconds=2400.0), None),
        ("C81-wall-time-over-limit", lambda d: coherent_build_change(d, elapsed_seconds=2400.001),
         "Cargo wall time must be positive and at most 2400 s"),
        ("C81-wall-shorter-than-cargo", lambda d: coherent_build_change(d, elapsed_seconds=852.998),
         "Cargo wall time differs from completion duration"),
        ("C82-unrounded-wall-time", lambda d: coherent_build_change(d, elapsed_seconds=2400.0004),
         "Cargo wall time must be positive and at most 2400 s"),
    ]


def raw_copy(root):
    summary = unique_json((root / "summary.json").read_bytes())
    for name in set(summary["supporting_artifacts"]) - set(SUPPORT):
        (root / name).unlink()
    (root / "validation.json").unlink()
    summary["artifacts"].pop("validation.json")
    summary.pop("fixture_size_measurement")
    summary["supporting_artifacts"] = {name: summary["supporting_artifacts"][name] for name in SUPPORT}
    write_json(root / "summary.json", summary)


def check_failure_cleanup(parent):
    run_parent = Path("D:/Temp") if os.name == "nt" else parent
    run = run_parent / f"xiao-r8-win-bytes-{uuid4().hex[:8]}"
    receipt = parent / "preflight-receipt"
    receipt.mkdir()
    marker = receipt / "keep.txt"
    marker.write_bytes(b"preexisting receipt\n")
    original_capture, original_run_path = bytes_probe.capture, bytes_probe.run_path
    if os.name != "nt":
        bytes_probe.run_path = lambda value: value.resolve()
    try:
        run.mkdir()
        try:
            bytes_probe.run_probe(run, receipt)
        except RuntimeError as error:
            require("receipt directory must exist and be empty" in str(error), str(error))
        else:
            raise RuntimeError("nonempty receipt was accepted")
        require(not run.exists() and list(receipt.iterdir()) == [marker]
                and marker.read_bytes() == b"preexisting receipt\n", "preflight cleanup or receipt preservation failed")
        if os.name == "nt":
            run.mkdir()
            result = subprocess.run(
                [sys.executable, "-B", str(HERE / "probe.py"), "--run-dir", str(run), "--receipt", str(receipt)],
                cwd=REPO, capture_output=True, timeout=60,
            )
            require(result.returncode != 0 and b"receipt directory must exist and be empty" in result.stderr
                    and not run.exists(), "normal probe entry did not clean up after preflight rejection")

        original_iterdir = type(receipt).iterdir

        def rejected_iterdir(path):
            if path == receipt:
                raise PermissionError("injected receipt enumeration failure")
            return original_iterdir(path)

        run.mkdir()
        (run / "fixture").mkdir()
        with patch.object(type(receipt), "iterdir", rejected_iterdir):
            try:
                bytes_probe.run_probe(run, receipt)
            except PermissionError as error:
                require(str(error) == "injected receipt enumeration failure", str(error))
            else:
                raise RuntimeError("injected receipt enumeration failure was accepted")
        require(not run.exists() and list(receipt.iterdir()) == [marker]
                and marker.read_bytes() == b"preexisting receipt\n", "permission failure left a run or changed the receipt")
        marker.unlink()

        def fail_capture(*_):
            raise RuntimeError("injected capture failure")

        bytes_probe.capture = fail_capture
        run.mkdir()
        try:
            bytes_probe.run_probe(run, receipt)
        except RuntimeError as error:
            require(str(error) == "injected capture failure", str(error))
        else:
            raise RuntimeError("injected capture failure was accepted")
        require(not run.exists() and sorted(path.name for path in receipt.iterdir()) == ["cleanup.json"]
                and unique_json((receipt / "cleanup.json").read_bytes())["removed"] is True,
                "failed capture did not clean up or published a summary")
    finally:
        bytes_probe.capture, bytes_probe.run_path = original_capture, original_run_path
        if run.exists():
            shutil.rmtree(run)


def check_prepare_timing(parent):
    """Run prepare with a simulated clock and an already successful build process."""
    root = parent.resolve()
    at_limit, over_limit = root / "prepare-at-limit", root / "prepare-over-limit"
    llvm = root / "llvm"
    (llvm / "bin").mkdir(parents=True)
    (llvm / "bin" / "llvm-config.exe").touch()
    vcvars = root / "vcvars64.bat"
    vcvars.touch()

    def checked_run_path(path):
        run = Path(path).resolve()
        require(run in (at_limit, over_limit), f"unexpected simulated run path: {run}")
        return run

    def fake_build(_argv, *, cwd, **_options):
        core = bytes_prepare.core_path(checked_run_path(cwd.parent))
        core.parent.mkdir(parents=True)
        core.write_bytes((cwd / bytes_prepare.MANIFEST).read_bytes())
        return launcher.Popen.return_value

    with (
        patch.object(bytes_prepare, "check_checkout", return_value=bytes_prepare.HEAD),
        patch.object(bytes_prepare, "run_path", checked_run_path),
        patch.object(bytes_prepare.previous, "VCVARS", vcvars),
        patch.object(prior, "LLVM", llvm),
        patch.object(prior, "file_sha", return_value=prior.RUNTIME_SHA),
        patch.object(prior, "materials_sha256"),
        patch.object(prior, "exe_machine", return_value=0x8664),
        patch.dict(os.environ, {"COMSPEC": r"C:\Windows\system32\cmd.exe"}),
        patch.object(bytes_prepare, "subprocess") as launcher,
        patch.object(bytes_prepare, "time") as clock,
        redirect_stdout(StringIO()),
    ):
        launcher.Popen.side_effect = fake_build
        process = launcher.Popen.return_value.__enter__.return_value
        process.poll.return_value = process.wait.return_value = 0

        clock.monotonic.side_effect = (0.0, 35.0, 2400.0)
        bytes_prepare.prepare(at_limit)
        process.wait.assert_called_once_with(timeout=2365.0)
        build_file = at_limit / "build.json"
        build = unique_json(build_file.read_bytes())
        require(build["elapsed_seconds"] == 2400.0 and build["exit"] == 0, "prepare rejected the exact time limit")

        # Even a process returned by wait(0) with exit 0 can have exceeded the wall-time budget.
        process.wait.reset_mock()
        clock.monotonic.side_effect = (0.0, 2400.0002, 2400.0004)
        try:
            bytes_prepare.prepare(over_limit)
        except RuntimeError as error:
            require("at most 2400 s: 2400.0004" in str(error), f"unexpected prepare rejection: {error}")
        else:
            raise RuntimeError("prepare accepted a build that exceeded the time limit before rounding")
        process.wait.assert_called_once_with(timeout=0)
        require(not over_limit.exists(), "over-limit prepare left a run directory")

    build["elapsed_seconds"] = 2400.0004
    write_json(build_file, build)
    receipt = root / "prepare-timing-receipt"
    receipt.mkdir()
    try:
        bytes_probe.stage_build(at_limit, receipt, b"", bytes_prepare.HEAD)
    except RuntimeError as error:
        require("at most 2400 s: 2400.0004" in str(error), f"unexpected probe rejection: {error}")
    else:
        raise RuntimeError("probe accepted a build record over the time limit")
    require(not list(receipt.iterdir()), "probe published evidence for an over-limit build")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    args = parser.parse_args()
    require(__debug__, "regressions require Python without optimization")
    source = args.receipt.resolve()
    summary = unique_json((source / "summary.json").read_bytes())
    temp_parent = Path("D:/Temp") if os.name == "nt" else Path("/mnt/d/Temp")
    passed = []
    with tempfile.TemporaryDirectory(prefix="xiao-r8-bytes-regress-", dir=temp_parent) as temporary:
        parent = Path(temporary)
        root = parent / "receipt"

        def reset():
            if root.exists():
                shutil.rmtree(root)
            shutil.copytree(source, root, copy_function=shutil.copyfile)

        def verify_receipt(raw=False):
            return verify.check_receipt(root, skip_git_status=True, offline_only=True, raw_capture=raw)

        reset()
        require(verify_receipt()["status"] == "ok", "positive publication failed")
        passed.append("valid-publication-copy")
        try:
            verify_receipt(raw=True)
        except WRITE_EXCEPTIONS as error:
            require("artifact index set" in str(error), f"published/raw mode rejection differs: {error}")
        else:
            raise RuntimeError("publication files were accepted with the raw-capture flag")
        passed.append("publication-files-rejected-in-raw-mode")
        raw_copy(root)
        require(verify_receipt(raw=True)["status"] == "ok", "positive raw capture failed")
        passed.append("valid-same-path-raw")
        change(root, "summary.json", ("warmup", "rustc", "elapsed_seconds"),
               summary["warmup"]["rustc"]["elapsed_seconds"] + 0.1)
        require(verify_receipt(raw=True)["status"] == "ok", "fresh raw measurement was rejected")
        passed.append("same-path-fresh-raw-measurement")
        for label, mutate, diagnosis in tests(summary):
            reset()
            mutate(root)
            try:
                verify_receipt()
            except WRITE_EXCEPTIONS as error:
                require(diagnosis in str(error), f"{label}: wrong rejection: {error}")
            else:
                raise RuntimeError(f"{label}: tampered receipt was accepted")
            passed.append(label)
        # The extra raw checks verify semantics independently of the publication digest.
        raw_labels = {"exact-size-off-by-one", "tail-before-sparse", "lock-offset", "lock-failed-witness",
                      "warmup-clang-compile", "core-io-too-small", "cache-rejection-mtime", "request-swap"}
        for label, mutate, diagnosis in tests(summary):
            if label not in raw_labels:
                continue
            reset()
            raw_copy(root)
            mutate(root)
            try:
                verify_receipt(raw=True)
            except WRITE_EXCEPTIONS as error:
                require(diagnosis in str(error), f"raw-{label}: wrong rejection: {error}")
            else:
                raise RuntimeError(f"raw-{label}: tampered receipt was accepted")
            passed.append("raw-" + label)

        raw_command = [sys.executable, "-B", str(HERE / "verify.py"), "--receipt", str(root),
                       "--skip-git-status", "--offline-only", "--raw-capture"]
        for label, mutate, diagnosis in raw_cli_tests():
            reset()
            raw_copy(root)
            mutate(root)
            result = subprocess.run(raw_command, cwd=REPO, capture_output=True, encoding="utf-8", timeout=240)
            if diagnosis is None:
                require(result.returncode == 0 and unique_json(result.stdout)["status"] == "ok",
                        f"{label}: expected raw success: {result.stdout!r} {result.stderr!r}")
            else:
                require(result.returncode == 1 and not result.stdout and diagnosis in result.stderr,
                        f"{label}: expected raw exit 1 and {diagnosis!r}: {result.stdout!r} {result.stderr!r}")
            passed.append("raw-" + label)

        command = [sys.executable, "-B", str(HERE / "verify.py"), "--receipt", str(source), "--offline-only",
                   "--skip-git-status"]
        result = subprocess.run(command, cwd=REPO, capture_output=True, timeout=240)
        require(result.returncode == 0 and unique_json(result.stdout)["status"] == "ok",
                f"normal CLI verification failed: {result.stdout!r} {result.stderr!r}")
        passed.append("normal-cli-entry")
        result = subprocess.run([sys.executable, "-B", "-O", *command[2:]], cwd=REPO, capture_output=True, timeout=60)
        require(result.returncode != 0 and b"without optimization" in result.stderr, "optimized verifier accepted")
        passed.append("python-O-rejected")
        check_failure_cleanup(parent)
        passed.extend(("nonempty-receipt-cleanup", "failed-capture-cleanup", "C77-preflight-permission-cleanup"))
        check_prepare_timing(parent)
        passed.extend(("C82-prepare-at-limit", "C82-prepare-rejects-before-rounding", "C82-probe-unrounded-wall-time"))
    require(not Path(temporary).exists(), "regression temporary directory remains")
    print(json.dumps({"status": "ok", "cases": len(passed), "checks": passed, "temporary_removed": True},
                     ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    main()
