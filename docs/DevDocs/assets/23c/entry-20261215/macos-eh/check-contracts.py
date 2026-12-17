"""Local workflow and receipt contracts. Fixtures below are synthetic, never CI evidence."""

import copy
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

import yaml

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
MAC = HERE / "macos"
sys.path.insert(0, str(MAC))
sys.dont_write_bytecode = True

from eh_evidence import CANDIDATES, MAX_FILE, load, runner_context, sha, with_plugin, write


def module(filename):
    spec = importlib.util.spec_from_file_location(filename, MAC / (filename + ".py"))
    instance = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(instance)
    return instance


verify = module("verify-macos-eh")
finalize = module("finalize-macos-eh")
workflow_path = REPO / ".github/workflows/ollvm-macos-eh.yml"
ARCHIVED = HERE / "macos-eh-v1"


def validate_workflow(workflow):
    triggers = workflow["on"]
    assert triggers == {"workflow_dispatch": ""}
    assert workflow["permissions"] == {"contents": "read"}
    assert workflow["concurrency"] == {"group": "ollvm-macos-eh-${{ github.ref }}", "cancel-in-progress": "false"}
    job, = workflow["jobs"].values()
    assert job["runs-on"] == "macos-15" and job["timeout-minutes"] == "120"
    assert job["env"]["CARGO_BUILD_JOBS"] == "2"
    steps = {step["id"]: step for step in job["steps"] if "id" in step}
    assert list(steps) == ["prepare", "build", "probe", "verify"]
    prepare = steps["prepare"]["run"]
    for token in ("Darwin/arm64", "git archive", ".cargo/config.toml", "prepare-observer.py", "source-files.json",
                  "xollvm-observation.patch", "macos-formula-closure.json", "macos-lld-source.json",
                  'GITHUB_WORKSPACE="$EH_ROOT/xiao"', "compiled-macos-manifest.json",
                  '"$EH_ROOT/xiao/core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json"'):
        assert token in prepare, token
    assert "-p xiao-runtime --lib -j 2" in steps["build"]["run"]
    assert '"$recipe/prepare-macos-product.py"' in prepare
    assert "control.xiao" in prepare
    assert 'cd "$EH_ROOT/xiao"' in steps["build"]["run"]
    assert "probe-macos-eh.py" in steps["probe"]["run"]
    assert "verify-macos-eh.py" in steps["verify"]["run"]
    assert "steps.probe.outcome == 'failure'" in steps["verify"]["if"]
    stage, upload = job["steps"][-2:]
    assert stage["if"] == upload["if"] == "always()"
    assert 'finalize-macos-eh.py' in stage["run"] and '--raw "$EH_ROOT/raw" --upload "$EH_ROOT/upload"' in stage["run"]
    assert upload["uses"] == "actions/upload-artifact@v6"
    assert upload["with"]["path"] == (
        "${{ runner.temp }}/23c-macos-eh-${{ github.run_id }}-${{ github.run_attempt }}/upload")
    assert upload["with"]["name"] == "ollvm-macos-eh-${{ github.run_id }}-${{ github.run_attempt }}"
    assert upload["with"]["if-no-files-found"] == "error"
    assert sum(int(step.get("timeout-minutes", 0)) for step in job["steps"]) < 120


def reject(fn, label):
    try:
        fn()
    except (AssertionError, KeyError, OSError, ValueError):
        print(f"rejected {label}")
    else:
        raise AssertionError(label)


def fixture(receipt, sjlj_status):
    # Keep genuine prepare records as anchors, synthesize only successful/rejected candidate CLI branches.
    shutil.copytree(ARCHIVED, receipt)
    if sjlj_status == "not_run":
        return
    setup = receipt / "setup/prepare"
    manifest = load(setup / "compiled-macos-manifest.json")
    data = load(receipt / "summary.json")
    data.update(complete=True, eh_loader_negative_observed=sjlj_status == "rejected")
    commands = data["commands"]
    dwarf = data["candidates"]["dwarf"]
    plugin = {**dwarf["plugin"], "sha256": "7" * 64,
              "path": dwarf["plugin"]["path"].replace("/dwarf-build/", "/sjlj-build/")}
    sjlj = {**dwarf, "flag": CANDIDATES["sjlj"], "status": sjlj_status, "plugin": plugin,
            "core_sha256": "9" * 64, "independent_opt": "sjlj-opt"}
    data["candidates"]["sjlj"] = sjlj
    manifest_file = receipt / "sjlj-manifest.json"
    write(manifest_file, with_plugin(manifest, plugin))
    sjlj["manifest_sha256"] = sha(manifest_file)

    def clone(phase, **changes):
        source = "dwarf-" + phase
        label = "sjlj-" + phase
        row = copy.deepcopy(commands[source])
        row["argv"] = [arg.replace("/dwarf-build", "/sjlj-build").replace("dwarf-plain", "sjlj-plain")
                       for arg in row["argv"]]
        for stream in ("stdout", "stderr"):
            row[stream] = label + "." + stream + ".log"
            original = (receipt / commands[source][stream]).read_bytes()
            (receipt / row[stream]).write_bytes(original.replace(b"/dwarf-build", b"/sjlj-build"))
        row.update(changes)
        commands[label] = row
        return row

    for phase in ("build", "arch", "symbols", "dependencies", "core", "plain-run"):
        clone(phase)
    plain = clone("plain", core_sha256=sjlj["core_sha256"])
    opt = clone("opt")
    if sjlj_status == "rejected":
        symbol = "___gxx_personality_sj0"
        plugin["undefined_eh_symbols"] = [symbol]
        (receipt / "sjlj-symbols.stdout.log").write_bytes(f"0000 T _llvmGetPassPluginInfo\n U {symbol}\n".encode())
        opt.update(exit=1, missing_symbol=symbol)
        (receipt / opt["stderr"]).write_bytes(
            f"LLVM ERROR: Could not load library '{plugin['path']}': symbol not found: {symbol}\n".encode())
        initial = clone("initial", core_sha256=sjlj["core_sha256"], exit=2, code="X11-CLI-OBF-004", stage="obfuscation")
        write(receipt / initial["stdout"], {"type": "error", "exit_code": 2,
                                          "error": {"code": initial["code"], "phase": initial["stage"]}})
        fixed = commands["fixed-initial"]
        cache = {fixed["identity_sha256"] + "/artifact": fixed["exe_sha256"],
                 fixed["identity_sha256"] + "/success.json": "e" * 64}
        sjlj["protection"] = {"old_exe_sha256_before": plain["exe_sha256"],
                              "old_exe_sha256_after": plain["exe_sha256"], "cache_before_files": cache,
                              "cache_after_files": cache, "no_new_ir_or_bc": True, "no_staging": True}
        preserved = clone("initial-run")
        commands["sjlj-preserved-run"] = commands.pop("sjlj-initial-run")
        for stream in ("stdout", "stderr"):
            (receipt / preserved[stream]).rename(receipt / f"sjlj-preserved-run.{stream}.log")
            preserved[stream] = f"sjlj-preserved-run.{stream}.log"
    else:
        for phase in ("initial", "repeat"):
            row = clone(phase, core_sha256=sjlj["core_sha256"])
            identity = load(receipt / f"dwarf-{phase}.identity.json")
            identity["core_sha256"] = sjlj["core_sha256"]
            next(entry for entry in identity["tools"]["files"] if entry["role"] == "plugin")["sha256"] = plugin["sha256"]
            row["identity_sha256"] = verify.digest(identity)
            response = load(receipt / row["stdout"])
            published = json.loads(response["value"]["value"])
            published["identity_sha256"] = row["identity_sha256"]
            response["value"]["value"] = json.dumps(published)
            write(receipt / row["stdout"], response)
            write(receipt / f"sjlj-{phase}.identity.json", identity)
            clone(phase + "-run")
    write(receipt / "summary.json", data)


def workflow_contract():
    workflow = yaml.load(workflow_path.read_text(encoding="utf-8"), Loader=yaml.BaseLoader)
    validate_workflow(workflow)
    for label, wrong in (
        ("missing workflow_dispatch", {}),
        ("temporary push trigger", {"workflow_dispatch": "", "push": {"branches": ["codex/23a-ollvm-probe"]}}),
        ("push-only trigger", {"push": {"branches": ["codex/23a-ollvm-probe"]}}),
        ("extra pull_request trigger", {"workflow_dispatch": "", "pull_request": ""}),
    ):
        reject(lambda: validate_workflow({**workflow, "on": wrong}), label)
    print("workflow: macos-15 arm64 guard, dispatch-only, isolated prepare, bounded always upload")


def reindex(receipt):
    rows = []
    for path in sorted(receipt.rglob("*"), key=lambda item: item.relative_to(receipt).as_posix()):
        rel = path.relative_to(receipt).as_posix()
        if path.is_file() and rel not in {"index.json", "README.md"}:
            rows.append({"path": rel, "bytes": path.stat().st_size, "sha256": sha(path)})
    write(receipt / "index.json", {"schema_version": 1, "files": rows})


def offline_partial_contract(root):
    receipt = root / "partial"
    shutil.copytree(ARCHIVED, receipt)
    result = verify.verify_artifact(receipt, REPO)
    assert result == {"complete": False, "candidate_statuses": {"dwarf": "success", "sjlj": "not_run"},
                      "eh_loader_negative_observed": False}
    print("archived partial: root README accepted, original receipt valid and incomplete")
    (receipt / "extra.md").write_text("extra", encoding="utf-8")
    reject(lambda: verify.verify_index(receipt), "unindexed extra Markdown")
    (receipt / "extra.md").unlink()
    (receipt / "README.md").write_bytes(b"-----BEGIN PRIVATE KEY-----\nsynthetic\n")
    reject(lambda: verify.verify_index(receipt), "private marker in excluded README")
    shutil.copyfile(ARCHIVED / "README.md", receipt / "README.md")

    def restore(name):
        shutil.copyfile(ARCHIVED / name, receipt / name)
        shutil.copyfile(ARCHIVED / "index.json", receipt / "index.json")

    def alter(name, keys, value):
        item = load(receipt / name)
        parent = item
        for key in keys[:-1]:
            parent = parent[key]
        parent[keys[-1]] = value
        write(receipt / name, item)
        reindex(receipt)
        verify.verify_index(receipt)
        reject(lambda: verify.verify_artifact(receipt, REPO), f"reindexed partial {name}/{'.'.join(map(str, keys))}")
        restore(name)

    for name, keys, value in (
        ("ci.json", ("sha",), "f" * 40),
        ("ci.json", ("runner", "os"), "Linux"),
        ("ci.json", ("runner", "arch"), "X64"),
        ("ci.json", ("image", "os"), "macos14"),
        ("ci.json", ("image", "version"), "20261216.0602.2"),
        ("ci.json", ("outcomes", "probe"), "success"),
        ("ci.json", ("outcomes", "verify"), "success"),
        ("ci.json", ("complete",), True),
        ("ci.json", ("eh_loader_negative_observed",), True),
        ("verification.json", ("candidate_statuses", "sjlj"), "success"),
        ("verification.json", ("evidence_valid",), False),
        ("verification.json", ("complete",), True),
        ("verification.json", ("eh_loader_negative_observed",), True),
        ("summary.json", ("baseline", "core_sha256"), "e" * 64),
        ("summary.json", ("candidates", "dwarf", "core_sha256"), "e" * 64),
        ("summary.json", ("candidates", "dwarf", "plugin", "sha256"), "e" * 64),
        ("summary.json", ("source_inventory_sha256",), "e" * 64),
        ("summary.json", ("fixed_manifest_sha256",), "e" * 64),
        ("summary.json", ("source_archive_sha256",), "e" * 64),
        ("summary.json", ("complete",), True),
        ("summary.json", ("evidence_valid",), False),
        ("summary.json", ("eh_loader_negative_observed",), True),
        ("setup/prepare/host.json", ("uname",), "Darwin synthetic x86_64"),
        ("setup/prepare/dependencies.json", (0, "sha256"), "e" * 64),
        ("setup/prepare/brew-dependency-formulae.json", ("lld", "info", "formulae", 0, "installed", 0,
                                                     "poured_from_bottle"), False),
    ):
        alter(name, keys, value)
    name = "setup/tools.log"
    log = (receipt / name).read_bytes()
    commit, _, tail = log.partition(b"\n")
    assert len(commit) == 40
    (receipt / name).write_bytes(b"e" * 40 + b"\n" + tail)
    reindex(receipt)
    verify.verify_index(receipt)
    reject(lambda: verify.verify_artifact(receipt, REPO), "reindexed runner Git HEAD")
    restore(name)

    # Replacing both claimed archive digests cannot change the archive at the recorded commit.
    name = "setup/source-tar.sha256"
    (receipt / name).write_bytes(b"a" * 64 + (receipt / name).read_bytes()[64:])
    summary = load(receipt / "summary.json")
    summary["source_archive_sha256"] = "a" * 64
    write(receipt / "summary.json", summary)
    reindex(receipt)
    verify.verify_index(receipt)
    reject(lambda: verify.verify_artifact(receipt, REPO), "reindexed coordinated archive hash change")
    restore(name)
    restore("summary.json")

    # Keep summary and fixed manifest internally consistent, but change a pinned entry.
    name = "setup/prepare/compiled-macos-manifest.json"
    manifest = load(receipt / name)
    entry = next(entry for entry in manifest["files"] if entry["role"] == "plugin")
    entry["sha256"] = "e" * 64
    write(receipt / name, manifest)
    summary = load(receipt / "summary.json")
    summary["fixed_materials"][entry["path"]] = entry["sha256"]
    summary["fixed_manifest_sha256"] = sha(receipt / name)
    write(receipt / "summary.json", summary)
    host_name = "setup/prepare/host.json"
    host = load(receipt / host_name)
    host["manifest_sha256"] = summary["fixed_manifest_sha256"]
    write(receipt / host_name, host)
    reindex(receipt)
    verify.verify_index(receipt)
    reject(lambda: verify.verify_artifact(receipt, REPO), "reindexed fixed plugin with changed prepare manifest")
    restore(name)
    restore("summary.json")
    restore(host_name)
    (receipt / "verification.json").unlink()
    reindex(receipt)
    verify.verify_index(receipt)
    reject(lambda: verify.verify_artifact(receipt, REPO), "reindexed partial missing saved verification")


def manual_command_contract(root):
    command = re.search(r"(?ms)^```bash\n(.*?)^```$", (HERE / "commands.md").read_text(encoding="utf-8"))[1]
    harness = r"""
export EH_ROOT="$(pwd)/eh"
export GITHUB_WORKSPACE="$PWD" OBF_SDK="$PWD/sdk"
mkdir -p "$EH_ROOT/raw"
python3() {
  case "$1" in
    */probe-macos-eh.py) printf 'probe\n' >> "$EH_ROOT/calls"; return "$TEST_PROBE" ;;
    */verify-macos-eh.py)
      printf 'verify\n' >> "$EH_ROOT/calls"
      printf 'synthetic\n' > "$EH_ROOT/raw/verification.json"
      return "$TEST_VERIFY" ;;
    */finalize-macos-eh.py)
      printf 'finalize\n' >> "$EH_ROOT/calls"
      printf '%s %s %s %s\n' "$PREPARE_OUTCOME" "$BUILD_OUTCOME" "$PROBE_OUTCOME" "$VERIFY_OUTCOME" > "$EH_ROOT/outcomes"
      return "$TEST_FINALIZE" ;;
  esac
  return 127
}
"""
    for name, codes, expected_exit, outcomes in (
        ("complete", (0, 0, 0), 0, "success success success success"),
        ("partial", (1, 1, 1), 1, "success success failure failure"),
        ("verify-failure", (0, 7, 1), 7, "success success success failure"),
        ("finalize-failure", (0, 0, 3), 3, "success success success success"),
    ):
        work = root / ("shell-" + name)
        work.mkdir()
        env = dict(os.environ, TEST_PROBE=str(codes[0]), TEST_VERIFY=str(codes[1]), TEST_FINALIZE=str(codes[2]))
        result = subprocess.run(["bash", "--noprofile", "--norc"], input=harness + command, cwd=work,
                                env=env, text=True, capture_output=True, timeout=20)
        assert result.returncode == expected_exit, (name, result)
        assert (work / "eh/calls").read_text().splitlines() == ["probe", "verify", "finalize"]
        assert (work / "eh/outcomes").read_text().strip() == outcomes
        assert (work / "eh/raw/verification.json").is_file()
        assert result.stdout.strip() == f"probe={codes[0]} verify={codes[1]} finalize={codes[2]}"
        print(f"manual commands {name}: ran probe, verify and finalize; exit {expected_exit}")


def main():
    workflow_contract()
    if sys.argv[1:] == ["--workflow-only"]:
        return
    assert not sys.argv[1:]

    with tempfile.TemporaryDirectory(prefix="xiao-macos-eh-contracts-") as directory:
        root = Path(directory)
        if sys.platform != "darwin":
            nonmac = subprocess.run([sys.executable, str(MAC / "probe-macos-eh.py"), "--repo", str(REPO),
                                     "--root", str(root / "should-not-exist"), "--sdk", str(root)],
                                     capture_output=True, text=True, timeout=20)
            assert nonmac.returncode == 2 and "requires Darwin arm64" in nonmac.stderr
            assert not (root / "should-not-exist").exists()
            print("non-Darwin probe guard")
        optimized = subprocess.run([sys.executable, "-O", str(MAC / "verify-macos-eh.py"), "--help"],
                                   capture_output=True, text=True, timeout=20,
                                   env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"})
        assert optimized.returncode != 0 and "require Python assertions" in optimized.stderr
        print("optimized Python cannot disable contracts")

        for status in ("success", "rejected", "not_run"):
            receipt = root / status
            fixture(receipt, status)
            result = verify.verify_pipeline(receipt, REPO)
            assert result["complete"] is (status != "not_run")
            assert result["eh_loader_negative_observed"] is (status == "rejected")
            print(f"synthetic {status}: {result}")
        offline_partial_contract(root)
        manual_command_contract(root)

        receipt = root / "rejected"
        data = load(receipt / "summary.json")
        for label, mutate in (
            ("old EXE changed", lambda item: item["candidates"]["sjlj"]["protection"].update(old_exe_sha256_after="0" * 64)),
            ("empty cache", lambda item: item["candidates"]["sjlj"]["protection"].update(cache_before_files={}, cache_after_files={})),
            ("wrong stage", lambda item: item["commands"]["sjlj-initial"].update(stage="tool-digest")),
            ("negative flag removed", lambda item: item.update(eh_loader_negative_observed=False)),
            ("wrong core identity", lambda item: item["commands"]["sjlj-initial"].update(core_sha256="0" * 64)),
            ("candidate build inside CLI work", lambda item: item["commands"]["sjlj-configure"].update(
                cwd=item["commands"]["fixed-initial"]["cwd"])),
        ):
            changed = copy.deepcopy(data)
            mutate(changed)
            write(receipt / "summary.json", changed)
            reject(lambda: verify.verify_pipeline(receipt, REPO), label)
        write(receipt / "summary.json", data)
        loader = receipt / "sjlj-opt.stderr.log"
        stderr = loader.read_bytes()
        loader.write_bytes(stderr.replace(b"___gxx_personality_sj0", b"__ZTIN4llvm8TestTypeE"))
        reject(lambda: verify.verify_pipeline(receipt, REPO), "unrelated loader symbol")
        loader.write_bytes(stderr)

        partial = root / "not_run"
        data = load(partial / "summary.json")
        data["complete"] = True
        write(partial / "summary.json", data)
        reject(lambda: verify.verify_pipeline(partial, REPO), "not_run cannot complete")
        data["complete"] = False
        write(partial / "summary.json", data)

        original_ci = load(ARCHIVED / "ci.json")
        env = {name.upper() + "_OUTCOME": "success" for name in finalize.OUTCOMES}
        env.update(RUNNER_OS="macOS", RUNNER_ARCH="ARM64", GITHUB_SHA=original_ci["sha"],
                   GITHUB_RUN_ID=original_ci["run_id"], GITHUB_RUN_ATTEMPT=original_ci["run_attempt"],
                   GITHUB_WORKFLOW="OLLVM 23 isolated macOS arm64 EH probe",
                   GITHUB_REPOSITORY="Programming-Language-Xiao/Xiao",
                   GITHUB_REF="refs/heads/codex/23a-ollvm-probe",
                   GITHUB_EVENT_NAME="push",
                   ImageOS=original_ci["image"]["os"], ImageVersion=original_ci["image"]["version"])
        verified = verify.verify_pipeline(receipt, REPO)
        saved = dict(verified, schema_version=1, evidence_valid=True, release_authorized=False)
        write(receipt / "verification.json", saved)
        write(receipt / "verify.stdout.log", saved)
        commands = load(receipt / "summary.json")["commands"]
        log_lines = [json.dumps({"ci_context": runner_context(env)})]
        log_lines.extend(f"{label} {row['exit']} {row['seconds']}" for label, row in commands.items())
        (receipt / "probe.stdout.log").write_text("\n".join(log_lines) + "\n", encoding="utf-8")
        upload = root / "upload"
        raw = root / "synthetic-raw"
        shutil.copytree(receipt, raw, ignore=shutil.ignore_patterns("ci.json", "index.json", "omitted.json", "README.md"))
        assert finalize.stage(raw, upload, env)["complete"]
        assert verify.verify_index(upload)["eh_loader_negative_observed"] is True
        imported = subprocess.run([sys.executable, str(MAC / "verify-macos-eh.py"), "--receipt", str(upload),
                                  "--repo", str(REPO), "--artifact"], capture_output=True, text=True, timeout=20)
        assert imported.returncode == 0, imported.stderr
        ci_bad_event = load(upload / "ci.json")
        ci_bad_event["event"] = "schedule"
        write(upload / "ci.json", ci_bad_event)
        reindex(upload)
        reject(lambda: verify.verify_index(upload), "unsupported CI event")
        ci_bad_event["event"] = "workflow_dispatch"
        write(upload / "ci.json", ci_bad_event)
        reindex(upload)
        reject(lambda: verify.verify_index(upload), "first run event changed to dispatch")
        ci_bad_event["event"] = "push"
        ci_bad_event["run_id"] = "50091427119"
        write(upload / "ci.json", ci_bad_event)
        reindex(upload)
        assert verify.verify_index(upload)["event"] == "push"
        ci_bad_event["event"] = "workflow_dispatch"
        write(upload / "ci.json", ci_bad_event)
        reindex(upload)
        assert verify.verify_index(upload)["event"] == "workflow_dispatch"
        ci_bad_event["event"] = "push"
        ci_bad_event["run_id"] = original_ci["run_id"]
        write(upload / "ci.json", ci_bad_event)
        reindex(upload)
        (upload / "sjlj-initial.stdout.log").write_text("tampered", encoding="utf-8")
        reject(lambda: verify.verify_index(upload), "changed indexed file")

        (partial / "large.log").write_bytes(b"x" * MAX_FILE)
        (partial / "opaque.log").write_bytes(b"-----BEGIN PRIVATE KEY-----\nsynthetic fixture\n")
        (partial / "private.key").write_bytes(b"fake")
        (partial / "plugin.dylib").write_bytes(b"fake")
        bad = root / "bounded-partial"
        raw = root / "partial-raw"
        shutil.copytree(partial, raw, ignore=shutil.ignore_patterns("ci.json", "index.json", "omitted.json", "README.md"))
        ci = finalize.stage(raw, bad, {**env, "PROBE_OUTCOME": "failure", "VERIFY_OUTCOME": "failure"})
        assert not ci["complete"] and ci["omitted_count"] == 4
        assert all(not (bad / name).exists() for name in ("large.log", "opaque.log", "private.key", "plugin.dylib"))
        assert verify.verify_index(bad)["complete"] is False
        empty = root / "empty-build-receipt"
        ci = finalize.stage(root / "missing-raw", empty, {**env, "PREPARE_OUTCOME": "failure"})
        assert not ci["complete"] and verify.verify_index(empty)["complete"] is False
        reject(lambda: verify.verify_artifact(empty, REPO), "missing summary cannot establish valid evidence")
        print("always collection: partial artifacts indexed; private, binary and exact-1MiB inputs omitted")
    print("PASS local contracts. Archived macOS partial replayed; no new macOS run.")


if __name__ == "__main__":
    main()
