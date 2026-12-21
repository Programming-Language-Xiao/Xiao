"""Independently verify raw macOS R8 receipts or the downloaded CI artifact."""

import argparse
import json
from collections import Counter
from pathlib import Path, PurePosixPath

from r8_contract import (BATCH, CANDIDATE, CASES, CLI_FLAGS, CLI_TIMEOUT, DATA, DOMAIN, EXPECTED_CODE,
                         FILE_LIMIT, FIXED, HEAD, LOGS, MANIFEST, MAX_BYTES, MAX_DEPTH, MAX_ENTRIES,
                         POLICY, RECIPE, RSS_INTERVAL, SAMPLE, STEPS, TOOL_OVERRIDES, archive_sha,
                         check_manifests, git_blob, is_sha, json_bytes, load, reject_keys, sha,
                         sha_bytes, write)


def bounded(path):
    assert path.is_file() and not path.is_symlink() and not path.parent.is_symlink(), path
    assert path.stat().st_size < FILE_LIMIT, path
    data = path.read_bytes()
    reject_keys(data, path)
    return data


def check_artifact(receipt):
    index = json.loads(bounded(receipt / "index.json"))
    files = {path.relative_to(receipt).as_posix() for path in receipt.rglob("*") if not path.is_dir() or path.is_symlink()}
    assert files == set(index) | {"index.json"}, "unindexed artifact file"
    expected_files = {*DATA, *LOGS, "verification.json", "ci.json"}
    assert set(index) <= expected_files, "unexpected artifact file"
    for name, meta in index.items():
        data = bounded(receipt / name)
        assert meta == {"bytes": len(data), "sha256": sha_bytes(data)}, f"artifact digest: {name}"
    ci = load(receipt / "ci.json")
    assert ci["batch"] == BATCH and ci["source_commit"] == HEAD and is_sha_commit(ci["sha"])
    assert ci["event"] in ("push", "workflow_dispatch") and ci["runner"] == {"os": "macOS", "arch": "ARM64"}
    assert ci["repository"] and ci["run_id"].isdecimal() and ci["run_attempt"].isdecimal(), "missing run context"
    if ci["event"] == "push":
        assert ci["ref"] == "refs/heads/codex/23a-ollvm-probe", ci["ref"]
    assert ci["outcomes"] == dict.fromkeys(STEPS, "success"), f"incomplete CI: {ci['outcomes']}"
    assert set(index) == expected_files and not ci["omitted_oversize"], "incomplete artifact"


def is_sha_commit(value):
    return isinstance(value, str) and len(value) == 40 and all(char in "0123456789abcdef" for char in value)


def check_inputs(receipt, repo, summary, work):
    source = load(receipt / "setup/source.json")
    template = git_blob(repo, MANIFEST)
    fixed, candidate = load(receipt / FIXED), load(receipt / CANDIDATE)
    assert source == {
        "commit": HEAD, "archive_sha256": archive_sha(repo),
        "template_sha256": sha_bytes(template), "sample_sha256": sha_bytes(git_blob(repo, SAMPLE)),
    }, "pinned Git archive or source digest"
    check_manifests(json.loads(template), fixed, candidate, work / "fixture", PurePosixPath(summary["sdk"]))
    core = summary["core"]
    assert (receipt / CANDIDATE).read_bytes() == json_bytes(candidate)
    assert core["format"] == "Mach-O arm64" and is_sha(core["sha256"])
    assert core["embedded_manifest_sha256"] == sha(receipt / CANDIDATE)
    fixed_sha = sha(receipt / FIXED)
    assert summary["fixed_manifest_sha256"] == load(receipt / "setup/host.json")["manifest_sha256"] == fixed_sha

    tools = {entry["role"]: entry for entry in fixed["files"]}
    linker = load(receipt / "setup/linker-identity.json")
    assert "23.1.7" in linker["version"].split()
    assert (linker["path"], linker["sha256"]) == (tools["linker"]["path"], tools["linker"]["sha256"])
    assert PurePosixPath(tools["plugin"]["path"]).parent == work / "prepare-work/plugin-build"
    assert load(receipt / "setup/source-identity.json") == json.loads(git_blob(repo, f"{RECIPE}/source-identity.json"))
    closure = git_blob(repo, f"{RECIPE}/macos-formula-closure.json")
    assert (receipt / "setup/fixed-runtime-formula-closure.json").read_bytes() == closure
    scope = load(receipt / "setup/brew-dependency-scope.json")
    assert scope["runtime_formula_closure_verified"] is True and scope["frozen_closure_sha256"] == sha_bytes(closure)
    assert sorted(scope["checked_formulae"]) == sorted(json.loads(closure)["formulae"])
    assert tools["formula-closure"]["sha256"] == sha_bytes(closure)

    versions = (receipt / "setup/tools.txt").read_text(encoding="utf-8").splitlines()
    assert any(line.startswith("rustc 1.96.0 ") for line in versions) and "bun 1.4.5" in versions
    assert "Darwin/arm64" in versions
    cli = work / "cli"
    assert summary["overrides"] == {
        **{key: tools[role]["path"] for role, key in TOOL_OVERRIDES.items()},
        "XIAO_CORE_PATH": str(work / "target/debug/xiao-core"),
        "XIAO_RUNTIME_LIBRARY": str(work / "target/release/libxiao_runtime.a"),
        "XIAO_STDLIB_ROOT": str(work / "source/stdlib"), "XIAO_HOME": str(cli / "home"),
        "XIAO_GLOBAL_CONFIG": str(cli / "home/config.xiao"), "TMPDIR": str(cli / "tmp"),
    }, "CLI overrides must select the isolated core and pinned material"
    bun = PurePosixPath(summary["argv"][0])
    assert bun.is_absolute() and bun.name == "bun"
    assert summary["argv"][1:] == [
        str(work / "source/cli/ts/src/main.ts"), "build", str(cli / "sub-iterator.xiao"),
        "-o", str(cli / "sub-iterator"), *CLI_FLAGS,
    ], "expected the actual Bun CLI build"
    return source, candidate


def baseline_state(receipt, summary, source, manifest):
    payload = (receipt / "identity.json").read_bytes()
    key, identity = sha_bytes(payload), json.loads(payload)
    assert identity["domain"] == DOMAIN and identity["target"].startswith("triple=aarch64-apple-darwin;")
    assert identity["config"] == {"passes": ["sub"], "schema_version": 1, "seed": "1"}
    assert identity["optimization"] == 0 and identity["budget_policy"] == POLICY
    assert identity["rustc_version"].startswith("rustc 1.96.0 ")
    assert identity["core_sha256"] == summary["core"]["sha256"] and identity["source_sha256"] == source["sample_sha256"]
    assert Counter((entry["role"], entry["sha256"]) for entry in identity["tools"]["files"]) == Counter(
        (entry["role"], entry["sha256"]) for entry in manifest["files"]
    ), "EXE identity must bind the fixed compiler tools and plugin"
    link = identity["runtime_link_inputs"]
    assert is_sha(summary["runtime_sha256"])
    assert [entry["sha256"] for entry in link["archives"]] == [summary["runtime_sha256"]]
    roots = link["sdk_crt_search_inputs"]
    assert len(roots) == len(manifest["link_directories"]) and roots[0] == {"files": []}
    assert all(root["files"] for root in roots[1:]), "empty fixed SDK inventory"

    success_path = receipt / "success.json"
    success = load(success_path)
    assert success["domain"] == DOMAIN and success["success"] is True and success["key"] == key
    assert success["identity"] == identity and is_sha(success["exe_sha256"])
    cache_path = f"{DOMAIN}/{key}"
    cache = {f"{cache_path}/success.json": sha(success_path), f"{cache_path}/artifact": success["exe_sha256"]}
    if success["map_sha256"] is not None:
        assert is_sha(success["map_sha256"])
        cache[f"{cache_path}/artifact.map"] = success["map_sha256"]
    return {"exe_sha256": success["exe_sha256"], "identity_sha256": key, "residue": [],
            "cache_dirs": [DOMAIN, cache_path], "cache_files": cache}


def check_cases(receipt, summary, baseline):
    assert [row["case"] for row in summary["records"]] == list(CASES), "missing or duplicate case"
    empty = {"exe_sha256": None, "identity_sha256": None, "cache_dirs": [], "cache_files": {}, "residue": []}
    for row in summary["records"]:
        case = row["case"]
        stage = CASES[case]
        prefix = receipt / "cases" / case
        fixture = row["fixture"]
        expected = {
            "inventory-entries": (MAX_ENTRIES + 1, 0, 0, 0),
            "inventory-depth": (0, MAX_DEPTH + 1, MAX_DEPTH + 1, 0),
            "inventory-bytes": (1, 0, 0, MAX_BYTES + 1),
        }.get(case, (0, 0, 0, 0))
        assert tuple(fixture[key] for key in ("files", "directories", "depth", "logical_bytes")) == expected, case
        assert 0 <= fixture["allocated_bytes"] < FILE_LIMIT and row["fixture_seconds"] >= 0, case
        assert row["fixture_empty_after"] is True, case
        assert row["before"] == (empty if case == "baseline-miss" else baseline), f"{case}: prior state"
        assert row["after"] == baseline, f"{case}: EXE, identity, cache or staging changed"

        assert row["timed_out"] is False and 0 < row["seconds"] <= CLI_TIMEOUT, case
        samples = load(prefix.with_suffix(".rss.json"))
        assert samples and all(type(rss) is int and rss > 0 and rss % 1024 == 0 for rss in samples), case
        assert row["rss_samples"] == len(samples) <= 1 + row["seconds"] / RSS_INTERVAL, case
        assert row["rss_peak_bytes"] == max(samples), case
        assert row["run_exit"] == 0 and prefix.with_suffix(".run.stdout.log").read_bytes() == b"1\n", case
        assert prefix.with_suffix(".run.stderr.log").read_bytes() == b"", case

        response = load(prefix.with_suffix(".stdout.log"))
        if stage is None:
            assert response["type"] == "result" and response["exit_code"] == row["exit"] == 0, case
            assert response["value"]["kind"] == "obfuscation", case
            published = json.loads(response["value"]["value"])
            assert published["published"] is True and published["identity_sha256"] == baseline["identity_sha256"], case
            assert published["cache_hit"] is (case == "baseline-hit") and published["passes"] == ["sub"], case
        else:
            assert row["seconds"] < 300, f"{case}: diagnostic could be the product deadline"
            assert response["type"] == "error" and response["exit_code"] == row["exit"] == 2, case
            assert (response["error"]["code"], response["error"]["phase"]) == (EXPECTED_CODE, stage), case


def verify(receipt, repo):
    for name in (*DATA, *LOGS):
        bounded(receipt / name)
    summary = load(receipt / "summary.json")
    assert summary["batch"] == BATCH and summary["complete"] is True
    assert (summary["system"], summary["arch"]) == ("Darwin", "arm64")
    assert summary["rss"] == {"source": "/bin/ps pid,ppid,rss", "sleep_seconds": RSS_INTERVAL, "lower_bound": True}
    work = PurePosixPath(summary["work"])
    assert work.is_absolute() and work.name == "work" and work.parent.name.startswith("23c-r8-macos-")
    assert load(receipt / "cleanup.json") == {"work": str(work), "removed": True}, "runner work cleanup"
    source, manifest = check_inputs(receipt, repo, summary, work)
    baseline = baseline_state(receipt, summary, source, manifest)
    check_cases(receipt, summary, baseline)
    return {"batch": BATCH, "source_commit": HEAD, "complete": True, "cases": list(CASES),
            "identity_sha256": baseline["identity_sha256"], "exe_sha256": baseline["exe_sha256"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--repo", type=Path, default=Path(__file__).resolve().parents[6])
    parser.add_argument("--raw", action="store_true", help="verify the runner receipt before packaging")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if not args.raw:
        check_artifact(args.receipt)
    result = verify(args.receipt, args.repo)
    if not args.raw:
        assert load(args.receipt / "verification.json") == result, "CI verification receipt"
    if args.output is not None:
        write(args.output, result)
    print(json.dumps(result))


if __name__ == "__main__":
    main()
