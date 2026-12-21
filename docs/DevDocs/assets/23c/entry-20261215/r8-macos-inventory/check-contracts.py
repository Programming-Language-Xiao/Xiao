"""Check the workflow and receipt contract locally with disposable synthetic results."""

import copy
import importlib.util
import json
import subprocess
import sys
import tempfile
from pathlib import Path, PurePosixPath

import yaml

sys.dont_write_bytecode = True

from r8_contract import (BATCH, CANDIDATE, CASES, CLI_FLAGS, DATA, DOMAIN, EXPECTED_CODE, FILE_LIMIT,
                         FIXED, HEAD, LOGS, MAX_BYTES, MAX_DEPTH, MAX_ENTRIES, MAX_LOOKUPS, MAX_ROOTS,
                         POLICY, RECIPE, RSS_INTERVAL, STEPS, TOOL_OVERRIDES, git_blob, json_bytes,
                         load, sha, sha_bytes, with_fixture, write)
from finalize import cleanup, collect

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
WORKFLOW = ".github/workflows/ollvm-macos-r8.yml"


def script(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def check_workflow():
    workflow = yaml.load((REPO / WORKFLOW).read_text(encoding="utf-8"), Loader=yaml.BaseLoader)
    triggers = workflow["on"]
    assert triggers["workflow_dispatch"] == "" and set(triggers) <= {"workflow_dispatch", "push"}
    folder = HERE.relative_to(REPO).as_posix()
    if "push" in triggers:
        assert triggers["push"] == {"branches": ["codex/23a-ollvm-probe"], "paths": [WORKFLOW, f"{folder}/*.py"]}
    assert workflow["permissions"] == {"contents": "read"}
    job = workflow["jobs"]["macos-r8-arm64"]
    assert job["runs-on"] == "macos-15" and job["timeout-minutes"] == "120"
    assert job["env"]["R8_SCRIPTS"] == folder
    by_id = {step["id"]: step for step in job["steps"] if "id" in step}
    assert list(by_id) == [*STEPS, "finalize"] and not any("continue-on-error" in step for step in job["steps"])
    assert "dtolnay/rust-toolchain@1.96.0" in [step.get("uses") for step in job["steps"]]
    assert any(step.get("uses") == "oven-sh/setup-bun@v2" and step["with"]["bun-version"] == "1.4.5"
               for step in job["steps"])
    for phase, tokens in {
        "snapshot": ("Darwin/arm64", 'prepare-macos-r8.py" snapshot'),
        "prepare": ('GITHUB_WORKSPACE="$source"', "prepare-macos-product.py", "compiled-macos-manifest.json"),
        "build": ('prepare-macos-r8.py" candidate', 'cd "$R8_ROOT/work/source"',
                  "cargo build --locked", "-p xiao-driver --bin xiao-core", "-p xiao-runtime --lib"),
        "probe": ("probe-macos-r8.py",),
        "cleanup": ('finalize.py" cleanup',),
        "verify": ('git diff --exit-code "$GITHUB_SHA"', 'verify-macos-r8.py" --raw', "verification.json"),
        "finalize": ('finalize.py" collect',),
    }.items():
        assert all(token in by_id[phase]["run"] for token in tokens), phase
    assert "always()" in by_id["cleanup"]["if"] and "always()" in by_id["finalize"]["if"]
    assert set(by_id["finalize"]["env"]) == {f"{key.upper()}_OUTCOME" for key in STEPS}
    upload = job["steps"][-1]
    assert upload["uses"] == "actions/upload-artifact@v6" and "steps.finalize.outcome == 'success'" in upload["if"]
    assert upload["with"]["path"] == "${{ env.R8_ROOT }}/upload"
    assert upload["with"]["name"] == "ollvm-macos-r8-${{ github.run_id }}-${{ github.run_attempt }}"

    inputs = "core/rust/crates/xiao-codegen-llvm/src/obfuscation"
    source = git_blob(REPO, f"{inputs}/inputs.rs").decode()
    for value in (f"INVENTORY_ENTRIES: usize = {MAX_ENTRIES:_}", f"INVENTORY_DEPTH: usize = {MAX_DEPTH}",
                  "INVENTORY_BYTES: u64 = 2 * 1024 * 1024 * 1024", f"SEARCH_ROOTS_MAX: usize = {MAX_ROOTS}"):
        assert value in source, value
    budget = git_blob(REPO, f"{inputs}/identity_budget.rs").decode()
    assert f"MAX_LOOKUPS: usize = {MAX_LOOKUPS:_}" in budget and MAX_BYTES == 2_147_483_648
    assert budget.index("if metadata.len() > self.max_bytes - self.bytes") < budget.index("File::open(path)")

    shell_code = "\n".join(step["run"] for step in job["steps"] if "run" in step)
    bash = subprocess.run(["bash", "-n"], input=shell_code.encode(), capture_output=True, timeout=30)
    assert bash.returncode == 0, bash.stderr.decode(errors="replace")


def fixture(root):
    receipt = root / "receipt"
    (receipt / "setup").mkdir(parents=True)
    (receipt / "cases").mkdir()
    (root / "work").mkdir()
    script("prepare-macos-r8").snapshot(REPO, root / "work", receipt)
    cleanup(root)
    assert load(receipt / "cleanup.json")["removed"] and not (root / "work").exists()

    reference = HERE.parent / "r8-bounds/macos-r8-v2/tls/setup"
    fixed = load(reference / "compiled-macos-manifest.json")
    work = PurePosixPath("/private/tmp/23c-r8-macos-contract/work")
    tools = {entry["role"]: entry for entry in fixed["files"]}
    tools["plugin"]["path"] = str(work / "prepare-work/plugin-build/Obfuscator.dylib")
    write(receipt / FIXED, fixed)
    write(receipt / CANDIDATE, with_fixture(fixed, work / "fixture"))
    write(receipt / "setup/host.json", {"manifest_sha256": sha(receipt / FIXED)})
    (receipt / "setup/linker-identity.json").write_bytes((reference / "linker-identity.json").read_bytes())
    (receipt / "setup/source-identity.json").write_bytes(git_blob(REPO, f"{RECIPE}/source-identity.json"))
    closure = git_blob(REPO, f"{RECIPE}/macos-formula-closure.json")
    (receipt / "setup/fixed-runtime-formula-closure.json").write_bytes(closure)
    (receipt / "setup/brew-dependency-scope.json").write_bytes((reference / "brew-dependency-scope.json").read_bytes())
    write(receipt / "cleanup.json", {"work": str(work), "removed": True})
    for name in LOGS:
        (receipt / name).write_bytes(b"synthetic contract only\n")
    (receipt / "setup/tools.txt").write_bytes(b"Darwin/arm64\nrustc 1.96.0 (synthetic)\nbun 1.4.5\n")

    source = load(receipt / "setup/source.json")
    core_sha, runtime_sha, exe_sha = "1" * 64, "2" * 64, "3" * 64
    identity = {
        "domain": DOMAIN, "target": "triple=aarch64-apple-darwin;", "budget_policy": POLICY,
        "rustc_version": "rustc 1.96.0 (synthetic)", "optimization": 0,
        "config": {"passes": ["sub"], "schema_version": 1, "seed": "1"},
        "core_sha256": core_sha, "source_sha256": source["sample_sha256"],
        "tools": {"files": fixed["files"]},
        "runtime_link_inputs": {"archives": [{"sha256": runtime_sha}],
                                "sdk_crt_search_inputs": [{"files": []}, {"files": ["libSystem.tbd"]}]},
    }
    payload = json_bytes(identity)
    (receipt / "identity.json").write_bytes(payload)
    key = sha_bytes(payload)
    write(receipt / "success.json", {"domain": DOMAIN, "key": key, "success": True, "identity": identity,
                                    "exe_sha256": exe_sha, "map_sha256": None})
    cache = f"{DOMAIN}/{key}"
    state = {"exe_sha256": exe_sha, "identity_sha256": key, "residue": [], "cache_dirs": [DOMAIN, cache],
             "cache_files": {f"{cache}/artifact": exe_sha, f"{cache}/success.json": sha(receipt / "success.json")}}
    empty = {"exe_sha256": None, "identity_sha256": None, "cache_dirs": [], "cache_files": {}, "residue": []}
    cli = work / "cli"
    overrides = {key: tools[role]["path"] for role, key in TOOL_OVERRIDES.items()}
    overrides.update(XIAO_CORE_PATH=str(work / "target/debug/xiao-core"),
                     XIAO_RUNTIME_LIBRARY=str(work / "target/release/libxiao_runtime.a"),
                     XIAO_STDLIB_ROOT=str(work / "source/stdlib"), XIAO_HOME=str(cli / "home"),
                     XIAO_GLOBAL_CONFIG=str(cli / "home/config.xiao"), TMPDIR=str(cli / "tmp"))
    summary = {"batch": BATCH, "complete": True, "system": "Darwin", "arch": "arm64", "work": str(work),
               "sdk": str(PurePosixPath(fixed["link_directories"][0]).parents[1]),
               "overrides": overrides, "argv": ["/runner/bin/bun", str(work / "source/cli/ts/src/main.ts"), "build",
                                                str(cli / "sub-iterator.xiao"), "-o", str(cli / "sub-iterator"), *CLI_FLAGS],
               "core": {"sha256": core_sha, "format": "Mach-O arm64", "embedded_manifest_sha256": sha(receipt / CANDIDATE)},
               "runtime_sha256": runtime_sha, "fixed_manifest_sha256": sha(receipt / FIXED),
               "rss": {"source": "/bin/ps pid,ppid,rss", "sleep_seconds": RSS_INTERVAL, "lower_bound": True}, "records": []}

    for case, stage in CASES.items():
        files, directories, size = {"inventory-entries": (20_001, 0, 0), "inventory-depth": (0, 17, 0),
                                    "inventory-bytes": (1, 0, 2_147_483_649)}.get(case, (0, 0, 0))
        stats = {"files": files, "directories": directories, "depth": directories, "logical_bytes": size, "allocated_bytes": 0}
        code = 0 if stage is None else 2
        summary["records"].append(dict(case=case, fixture=stats, fixture_seconds=0.1, fixture_empty_after=True,
                                       before=empty if case == "baseline-miss" else state, after=state,
                                       exit=code, run_exit=0, seconds=1.0, timed_out=False, rss_samples=2, rss_peak_bytes=4096))
        prefix = receipt / "cases" / case
        if stage is None:
            published = {"published": True, "cache_hit": case == "baseline-hit", "passes": ["sub"], "identity_sha256": key}
            response = {"type": "result", "exit_code": code, "value": {"kind": "obfuscation", "value": json.dumps(published)}}
        else:
            response = {"type": "error", "exit_code": code, "error": {"code": EXPECTED_CODE, "phase": stage}}
        write(prefix.with_suffix(".stdout.log"), response)
        write(prefix.with_suffix(".rss.json"), [2048, 4096])
        prefix.with_suffix(".stderr.log").write_bytes(b"")
        prefix.with_suffix(".run.stdout.log").write_bytes(b"1\n")
        prefix.with_suffix(".run.stderr.log").write_bytes(b"")
    write(receipt / "summary.json", summary)
    assert all((receipt / name).is_file() for name in DATA)
    return receipt, state


def rejects(label, action):
    try:
        action()
    except (AssertionError, ValueError):
        print(f"rejected {label}")
    else:
        raise AssertionError(f"accepted {label}")


def check_receipts(root):
    verify = script("verify-macos-r8")
    receipt, state = fixture(root)
    result = verify.verify(receipt, REPO)
    write(receipt / "verification.json", result)
    summary = load(receipt / "summary.json")
    for label, key, value in (
        ("changed EXE", "exe_sha256", "a" * 64), ("changed identity", "identity_sha256", "b" * 64),
        ("changed cache", "cache_files", {}), ("IR residue", "residue", ["tmp/nested/input.ll"]),
        ("staging residue", "residue", [".xiao-obf-pending"]),
    ):
        changed = copy.deepcopy(summary)
        changed["records"][-1]["after"][key] = value
        rejects(label, lambda: verify.check_cases(receipt, changed, state))
    changed = copy.deepcopy(summary)
    changed["records"][-1]["fixture"]["allocated_bytes"] = FILE_LIMIT
    rejects("non-sparse byte fixture", lambda: verify.check_cases(receipt, changed, state))
    changed = copy.deepcopy(summary)
    changed["records"][-1]["rss_peak_bytes"] = 8192
    rejects("unbound RSS aggregate", lambda: verify.check_cases(receipt, changed, state))
    path = receipt / "cases/inventory-depth.stdout.log"
    raw = path.read_bytes()
    response = load(path)
    response["error"]["phase"] = "identity-resource-budget"
    write(path, response)
    rejects("wrong diagnostic stage", lambda: verify.check_cases(receipt, summary, state))
    path.write_bytes(raw)

    path = receipt / CANDIDATE
    raw = path.read_bytes()
    manifest = load(path)
    manifest["files"].pop()
    write(path, manifest)
    rejects("candidate material drift", lambda: verify.check_inputs(receipt, REPO, summary, PurePosixPath(summary["work"])))
    path.write_bytes(raw)

    env = {f"{step.upper()}_OUTCOME": "success" for step in STEPS}
    env.update(GITHUB_SHA=HEAD, GITHUB_EVENT_NAME="push", GITHUB_REF="refs/heads/codex/23a-ollvm-probe",
               GITHUB_REPOSITORY="synthetic/local-contract", GITHUB_RUN_ID="1", GITHUB_RUN_ATTEMPT="1",
               RUNNER_OS="macOS", RUNNER_ARCH="ARM64")
    (receipt / "unbound.log").write_bytes(b"this file must not be archived\n")
    (receipt / "setup/core-build.log").write_bytes(b"x" * FILE_LIMIT)
    collect(root, env)
    bundle = root / "upload"
    verify.check_artifact(bundle)
    assert verify.verify(bundle, REPO) == result and not (bundle / "unbound.log").exists()
    assert load(bundle / "ci.json")["log_excerpts"]["setup/core-build.log"] == FILE_LIMIT
    (bundle / "cases/baseline-hit.stdout.log").write_bytes(b"{}")
    rejects("modified indexed CLI output", lambda: verify.check_artifact(bundle))
    (bundle / "index.json").unlink()
    rejects("missing artifact index", lambda: verify.check_artifact(bundle))

    partial = root / "partial"
    (partial / "receipt/setup").mkdir(parents=True)
    (partial / "receipt/setup/core-build.log").write_bytes(b"synthetic Cargo build failure\n")
    (partial / "receipt/summary.json").write_bytes(b"x" * FILE_LIMIT)
    env.update(BUILD_OUTCOME="failure", PROBE_OUTCOME="skipped", VERIFY_OUTCOME="skipped")
    collect(partial, env)
    ci = load(partial / "upload/ci.json")
    assert ci["outcomes"]["build"] == "failure" and ci["omitted_oversize"] == {"summary.json": FILE_LIMIT}
    rejects("partial CI as successful evidence", lambda: verify.check_artifact(partial / "upload"))
    (partial / "receipt/setup/core-build.log").write_bytes(b"-----BEGIN TEST PRIVATE KEY-----")
    rejects("private key in selected log", lambda: collect(partial, env))


if __name__ == "__main__":
    check_workflow()
    with tempfile.TemporaryDirectory(prefix="r8-macos-contract-") as temporary:
        check_receipts(Path(temporary).resolve())
    print("23C-R8 macOS workflow and synthetic receipt contract passed")
