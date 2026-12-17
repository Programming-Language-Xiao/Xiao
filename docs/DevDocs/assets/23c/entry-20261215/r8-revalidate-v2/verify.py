"""Compare this batch's actual CLI evidence with the two archived link identities."""

import argparse
import hashlib
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parent
REPO = ASSETS.parents[4]
SOURCE = "87bbf683a1b3c31bed6d058ca668ba03e7d21a94"
POLICY = "23c-128x-64MiB-300s-1GiB-v1"
RUN = {"exit": 0, "stdout_hex": "310a", "stderr_hex": ""}
REJECTIONS = {
    "text-size": ("X11-CLI-OBF-007", "link-text-size"),
    "symlink-escape": ("X11-CLI-OBF-003", "link-input-outside-manifest-roots"),
}


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def identity_digest(value):
    data = json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"))
    return hashlib.sha256(data.encode("utf-8")).hexdigest()


def inventory_changes(current, historical):
    inventory_key = "sdk_crt_search_inputs"
    assert {k: v for k, v in current.items() if k != inventory_key} == {
        k: v for k, v in historical.items() if k != inventory_key
    }
    changes = []
    for index, (new_root, old_root) in enumerate(zip(current[inventory_key], historical[inventory_key], strict=True)):
        for new, old in zip(new_root["files"], old_root["files"], strict=True):
            assert new["name"] == old["name"], (index, new, old)
            if new["sha256"] != old["sha256"]:
                changes.append({"root_index": index, "name": new["name"],
                                "historical_sha256": old["sha256"], "current_sha256": new["sha256"]})
    return changes


def verify_platform(name, directory, historical_counts, manifest):
    raw = HERE / directory
    summary = load(raw / "summary.json")
    assert summary["complete"] and summary["runtime_link_inputs_match_baseline"]
    assert summary["temporary_directory_removed"]
    assert summary["oversize_fixture_bytes"] == (1 << 20) + 1
    rows = summary["records"]
    assert [row["case"] for row in rows] == ["baseline", "candidate", "repeat", *REJECTIONS]

    identities = {}
    for row in rows:
        case = row["case"]
        stdout = load(raw / f"{case}.stdout.log")
        stderr_path = raw / f"{case}.stderr.log"
        assert stderr_path.is_file() and stderr_path.read_bytes() == b"", stderr_path
        assert row["argv"][2] == "build"
        assert row["argv"][-5:] == ["-O0", "-sub", "--obf-seed", "1", "--json"]
        assert (raw / f"{case}.run.stdout.log").read_bytes() == b"1\n"
        assert (raw / f"{case}.run.stderr.log").read_bytes() == b""
        assert row["exit"] == stdout["exit_code"], row
        if case in REJECTIONS:
            code, stage = REJECTIONS[case]
            assert row["status"] == "rejected" and row["exit"] == 2
            assert (row["code"], row["stage"]) == (code, stage)
            assert (stdout["error"]["code"], stdout["error"]["phase"]) == (code, stage)
            assert row["old_exe_sha256_before"] == row["old_exe_sha256_after"] == rows[2]["exe_sha256"]
            assert row["no_ir"] and row["cache_unchanged"] and row["staging_clean"]
            assert row["old_exe_run"] == RUN
            continue
        assert row["status"] == "success" and row["exit"] == 0 and row["run"] == RUN
        publication = json.loads(stdout["value"]["value"])
        assert publication["published"] is True
        assert row["cache_hit"] is publication["cache_hit"] is (case == "repeat")
        identity = load(raw / f"{case}.identity.json")
        assert publication["identity_sha256"] == row["identity_sha256"] == identity_digest(identity)
        expected_core = summary["baseline_core_sha256" if case == "baseline" else "core_sha256"]
        assert identity["core_sha256"] == expected_core and identity["budget_policy"] == POLICY
        assert identity["config"]["passes"] == ["sub"]
        identities[case] = identity

    assert identities["candidate"] == identities["repeat"]
    assert rows[1]["exe_sha256"] == rows[2]["exe_sha256"]
    inputs = identities["candidate"]["runtime_link_inputs"]
    assert inputs == identities["baseline"]["runtime_link_inputs"]
    assert summary["manifest_sha256"] == sha256(manifest)

    bounds = ASSETS / "r8-bounds" / f"{name}-cli"
    quota = ASSETS / "r8-cli-quota" / name
    history = {}
    for reference, identity_file in ((bounds, "candidate.identity.json"), (quota, "baseline-miss.identity.json")):
        old_inputs = load(reference / identity_file)["runtime_link_inputs"]
        changes = inventory_changes(inputs, old_inputs)
        if name == "wsl" and reference == bounds:
            assert len(changes) == 22 and {item["root_index"] for item in changes} == {0}, changes
        else:
            assert inputs == old_inputs, reference
        old_summary = load(reference / "summary.json")
        for key in ("runtime_sha256", "manifest_sha256", "plugin_sha256", "source_sha256"):
            assert summary[key] == old_summary[key], (reference, key)
        history[reference.parent.name] = {
            "identity": f"../{reference.parent.name}/{reference.name}/{identity_file}",
            "runtime_link_inputs_sha256": identity_digest(old_inputs),
            "runtime_link_inputs_equal": inputs == old_inputs,
            "inventory_name_order_equal": True,
            "inventory_digest_changes": changes,
        }
    inventory = inputs["sdk_crt_search_inputs"]
    assert [len(root["files"]) for root in inventory] == summary["inventory_files_per_root"] == historical_counts
    assert any(
        item["sha256"] == summary["runtime_sha256"] for item in inputs["archives"]
    ), "selected Runtime archive not bound in the executable"
    build_log = HERE / f"{name}-core-build.log"
    assert "Finished" in build_log.read_text(encoding="utf-8")
    return {
        "receipt": f"{directory}/summary.json",
        "build_log": build_log.name,
        "core_sha256": summary["core_sha256"],
        "baseline_core_sha256": summary["baseline_core_sha256"],
        "runtime_sha256": summary["runtime_sha256"],
        "manifest_sha256": summary["manifest_sha256"],
        "plugin_sha256": summary["plugin_sha256"],
        "source_sha256": summary["source_sha256"],
        "inventory_files_per_root": historical_counts,
        "inventory_sha256": identity_digest(inventory),
        "runtime_link_inputs_sha256": identity_digest(inputs),
        "history": history,
        "cache_hits": [row["cache_hit"] for row in rows[1:3]],
        "candidate_identity_sha256": rows[1]["identity_sha256"],
        "candidate_exe_sha256": rows[1]["exe_sha256"],
        "elapsed_seconds": {row["case"]: round(row["elapsed_seconds"], 3) for row in rows},
        "rejections": {
            case: {"exit": 2, "code": code, "stage": stage, "old_exe_cache_and_run_preserved": True,
                   "no_new_ir_or_bc": True, "staging_clean": True}
            for case, (code, stage) in REJECTIONS.items()
        },
        "run": RUN,
        "probe_temporary_directory_removed": True,
    }, inventory


def verify_wsl_aliases(manifest, inventory):
    roots = [Path(path).resolve(strict=True) for path in load(manifest)["link_directories"]]
    aliases = []
    inventory_only = []
    for root, recorded in zip(roots, inventory, strict=True):
        for entry in recorded["files"]:
            alias = root / entry["name"]
            if not alias.is_symlink():
                continue
            target = alias.resolve(strict=True)
            if target.is_relative_to(root):
                continue
            observed = sha256(target)
            assert observed == entry["sha256"], (alias, target)
            row = {"path": str(alias), "canonical_target": str(target), "sha256": observed}
            if any(target.is_relative_to(other) for other in roots):
                aliases.append(row)
            else:
                assert alias == Path("/usr/lib/gcc/x86_64-linux-gnu/15/liblto_plugin.so")
                assert target == Path("/usr/libexec/gcc/x86_64-linux-gnu/15/liblto_plugin.so")
                inventory_only.append(row)
    assert len(aliases) == 12, aliases
    assert {"libatomic.so", "libasan.so"} <= {Path(row["path"]).name for row in aliases}
    assert len(inventory_only) == 1, inventory_only
    return {"cross_root": aliases, "gcc_inventory_only": inventory_only}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wsl-sdk", action="store_true", help="hash the current WSL SDK's cross-root aliases")
    args = parser.parse_args()
    manifest_dir = REPO / "core/rust/crates/xiao-codegen-llvm/src/obfuscation"
    windows, _ = verify_platform("windows", "windows-cli-retry", [162, 8, 480, 15], manifest_dir / "windows.json")
    linux, inventory = verify_platform("wsl", "wsl-cli", [2328, 226], manifest_dir / "linux.json")
    initial = load(HERE / "windows-cli/summary.json")
    assert not initial["complete"] and len(initial["records"]) == 1
    failed = initial["records"][0]
    raw = load(HERE / "windows-cli/baseline.stdout.log")
    failed_stderr = HERE / "windows-cli/baseline.stderr.log"
    assert failed_stderr.is_file() and failed_stderr.read_bytes() == b"", failed_stderr
    assert (failed["exit"], failed["code"], failed["stage"]) == (70, "X11-CLI-OBF-003", None)
    assert (raw["exit_code"], raw["code"]) == (failed["exit"], failed["code"])

    summary = {
        "batch": "23C-R8-REVALIDATE",
        "requested_source": SOURCE,
        "cli_receipts_complete": True,
        "source_check_log": "source-check.log",
        "reused_probe": "../r8-bounds/probe-cli.py",
        "platforms": {"windows": windows, "wsl": linux},
        "windows_initial_attempt": {
            "receipt": "windows-cli/summary.json",
            "exit": failed["exit"],
            "code": failed["code"],
            "stage": failed["stage"],
            "elapsed_seconds": round(failed["elapsed_seconds"], 3),
            "status": "failed",
        },
        "not_repeated": ["r8-cli-quota/input-bytes", "r8-cli-quota/graph-nodes", "r8-cli-quota/script-tokens",
                         "macOS SDK and HTTP", "whole-build RSS hard bound"],
    }
    if args.wsl_sdk:
        assert sys.platform == "linux"
        manifest = manifest_dir / "linux.json"
        summary["wsl_sdk_aliases"] = verify_wsl_aliases(manifest, inventory)
        roots = load(manifest)["link_directories"]
        changes = linux["history"]["r8-bounds"]["inventory_digest_changes"]
        for change in changes:
            path = Path(roots[change["root_index"]]) / change["name"]
            assert sha256(path) == change["current_sha256"], path
        summary["wsl_changed_inventory_entries_verified_on_disk"] = len(changes)
        work = Path(load(HERE / "wsl-cli/summary.json")["records"][0]["argv"][3]).parent
        assert not work.exists()
        summary["wsl_probe_tmp_absent_on_disk"] = True
    if sys.platform == "win32":
        for receipt in ("windows-cli", "windows-cli-retry"):
            work = Path(load(HERE / receipt / "summary.json")["records"][0]["argv"][3]).parent
            assert not work.exists(), work
        summary["windows_probe_tmp_absent_on_disk"] = True
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
