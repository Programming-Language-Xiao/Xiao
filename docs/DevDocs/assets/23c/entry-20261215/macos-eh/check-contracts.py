"""Local workflow and receipt contracts. Fixtures below are synthetic, never CI evidence."""

import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile

import yaml

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
MAC = HERE / "macos"
sys.path.insert(0, str(MAC))
sys.dont_write_bytecode = True

from eh_evidence import CANDIDATES, MANIFEST, RECIPE, SAMPLE, MAX_FILE, POLICY, STDOUT, load, sha, with_plugin, write


def module(filename):
    spec = importlib.util.spec_from_file_location(filename, MAC / (filename + ".py"))
    instance = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(instance)
    return instance


verify = module("verify-macos-eh")
finalize = module("finalize-macos-eh")
workflow_path = REPO / ".github/workflows/ollvm-macos-eh.yml"
COMMIT = subprocess.check_output(["git", "-C", str(REPO), "rev-parse", "HEAD"], text=True).strip()


def tracked_sha(path):
    return hashlib.sha256(verify.git_blob(REPO, COMMIT, path)).hexdigest()


def validate_workflow(workflow):
    triggers = workflow["on"]
    assert triggers == {"workflow_dispatch": "", "push": {"branches": ["codex/23a-ollvm-probe"]}}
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
    except (AssertionError, KeyError, ValueError):
        print(f"rejected {label}")
    else:
        raise AssertionError(label)


def fixture(receipt, sjlj_status):
    receipt.mkdir()
    setup = receipt / "setup/prepare"
    setup.mkdir(parents=True)
    (receipt / "setup/source-tar.sha256").write_text("0" * 64 + "  source.tar\n", encoding="utf-8")
    identity = load(REPO / RECIPE / "source-identity.json")
    write(setup / "source-identity.json", identity)
    manifest = load(REPO / MANIFEST)
    path = "/tool/bin/opt"
    fixed_plugin = "/work/prepare-work/plugin-build/Obfuscator.dylib"
    fixed_sha, runtime_sha = "a" * 64, "b" * 64
    manifest.update(build_state="ready", link_directories=["/sdk/MacOSX.sdk/usr/lib"],
                    files=[{"role": role, "path": "/tool/bin/" + name, "sha256": "1" * 64}
                           for role, name in (("opt", "opt"), ("clang", "clang-23"),
                                              ("llvm-as", "llvm-as"), ("llc", "llc"))]
                    + [{"role": "plugin", "sha256": fixed_sha, "path": fixed_plugin}])
    write(setup / "compiled-macos-manifest.json", manifest)
    deps = "\t/usr/lib/libc++.1.dylib (compatibility version 1.0.0)\n"
    write(setup / "dependencies.json", [{"path": fixed_plugin, "otool": fixed_plugin + ":\n" + deps}])
    runtime = "/work/target/release/libxiao_runtime.a"
    core = "/work/target/debug/xiao-core"
    cases, commands = {}, {}
    data = {"schema_version": 1, "batch": "23C-MACOS-EH", "host": {"system": "Darwin", "arch": "arm64"},
            "commit": COMMIT, "policy": POLICY, "release_authorized": False,
            "template_manifest_sha256": tracked_sha(MANIFEST), "sample_sha256": tracked_sha(SAMPLE),
            "source_inventory_sha256": tracked_sha(RECIPE / "source-files.json"),
            "source_archive_sha256": "0" * 64,
            "source_identity": identity, "verified_source_files": 282,
            "fixed_manifest_sha256": sha(setup / "compiled-macos-manifest.json"),
            "runtime": {"path": runtime, "sha256": runtime_sha, "bytes": 10},
            "fixed_materials": {row["path"]: row["sha256"] for row in manifest["files"]} | {runtime: runtime_sha},
            "baseline": {"status": "success", "core_sha256": "4" * 64},
            "candidates": cases, "commands": commands, "fixed_sources_and_materials_match_before_after": True,
            "complete": sjlj_status in {"success", "rejected"},
            "eh_loader_negative_observed": sjlj_status == "rejected"}

    def cmd(label, argv, exit=0, stdout=b"", stderr=b"", cwd="/work/probe-work"):
        row = {"argv": argv, "stdout": label + ".stdout.log", "stderr": label + ".stderr.log",
               "cwd": cwd, "timed_out": False, "exit": exit, "seconds": .1}
        (receipt / row["stdout"]).write_bytes(stdout)
        (receipt / row["stderr"]).write_bytes(stderr)
        commands[label] = row
        return row

    def cli(label, core_sha, *, obf=True, ok=True, plugin_sha=None, hit=False):
        output = "/work/probe-work/obfuscated" if obf else "/work/probe-work/" + label
        argv = ["/bin/bun", "/repo/cli/ts/src/main.ts", "build", "/work/probe-work/control.xiao", "-o",
                output, "-O0", "--json"] + (["-fla", "--obf-seed", "1"] if obf else [])
        if ok:
            response = {"type": "result", "operation": "build", "exit_code": 0}
        else:
            response = {"type": "error", "exit_code": 2,
                        "error": {"code": "X11-CLI-OBF-004", "phase": "obfuscation"}}
        fields = {"core_sha256": core_sha, "exe_sha256": "5" * 64,
                  "overrides": {"XIAO_CORE_PATH": core, "XIAO_RUNTIME_LIBRARY": runtime, "XIAO_OPT": path,
                                "XIAO_CLANG": "/tool/bin/clang-23", "XIAO_LLVM_AS": "/tool/bin/llvm-as",
                                "XIAO_LLC": "/tool/bin/llc"}}
        if obf and ok:
            identity = {"core_sha256": core_sha, "budget_policy": POLICY, "config": {"passes": ["fla"], "seed": "1"},
                        "source_sha256": data["sample_sha256"],
                        "tools": {"files": [{"role": "plugin", "sha256": plugin_sha}]},
                        "runtime_link_inputs": {"archives": [{"sha256": runtime_sha}]},
                        "report": {"passes": [{"pass": "fla", "functions": [{"transformations": 2}]}]}}
            fields.update(cache_hit=hit, identity_sha256=verify.digest(identity))
            response["value"] = {"value": json.dumps({"published": True, "cache_hit": hit,
                                                     "identity_sha256": fields["identity_sha256"]})}
            write(receipt / f"{label}.identity.json", identity)
        if not ok:
            fields.update(code=response["error"]["code"], stage=response["error"]["phase"])
        row = cmd(label, argv, response["exit_code"], json.dumps(response).encode())
        row.update(fields)
        if ok:
            cmd(label + "-run", [output], stdout=STDOUT)
        return row

    cmd("fixed-core", ["cargo", "build"])
    cli("fixed-plain", "4" * 64, obf=False)
    fixed = cli("fixed-initial", "4" * 64, plugin_sha=fixed_sha)
    for model, flag in CANDIDATES.items():
        status = "success" if model == "dwarf" else sjlj_status
        case = cases[model] = {"flag": flag, "status": status}
        build = f"/work/candidates/{model}-build"
        cmd(model + "-configure", ["cmake", "-S", f"/work/candidates/{model}-wrapper",
                                   "-B", build, "-DCMAKE_OSX_ARCHITECTURES=arm64"], cwd="/work/candidates")
        if status == "not_run":
            case["stopped_at"] = "plugin_build"
        cmd(model + "-build", ["cmake", "--build", build, "--target", "Obfuscator", "--verbose", "-j", "2"],
            int(status == "not_run"), cwd="/work/candidates")
        source = "/work/observed-source/"
        translation_units = ["ObfuscationConfig.cpp", "PluginEntry.cpp"] + [f"fixture{i}.cpp" for i in range(49)]
        write(receipt / f"{model}-compile-commands.json",
              [{"file": source + filename, "command": shlex.join(
                  ["/tool/bin/clang++", "-stdlib=libc++", "-fexceptions", flag, "-c", source + filename])}
               for filename in translation_units])
        case["cpp_commands"] = 51
        if status == "not_run":
            continue
        plugin = case["plugin"] = {
            "path": f"{build}/fixed-source/Obfuscator.dylib", "bytes": 10,
            "sha256": ("6" if model == "dwarf" else "7") * 64,
            "arch": "arm64", "undefined_eh_symbols": ["___gxx_personality_sj0"],
            "dependencies": ["/usr/lib/libc++.1.dylib"], "dependencies_match_fixed": True}
        compiled = receipt / f"{model}-manifest.json"
        write(compiled, with_plugin(manifest, plugin))
        case.update(manifest_sha256=sha(compiled), core_sha256=("8" if model == "dwarf" else "9") * 64,
                    independent_opt=model + "-opt")
        cmd(model + "-arch", ["/usr/bin/lipo", "-archs", plugin["path"]], stdout=b"arm64\n")
        cmd(model + "-symbols", ["/tool/bin/llvm-nm", "--extern-only", plugin["path"]],
            stdout=b"0000 T _llvmGetPassPluginInfo\n U ___gxx_personality_sj0\n")
        cmd(model + "-dependencies", ["/usr/bin/otool", "-L", plugin["path"]],
            stdout=(plugin["path"] + ":\n" + deps).encode())
        cmd(model + "-core", ["cargo", "build"])
        rejected = status == "rejected"
        stderr = (f"LLVM ERROR: Could not load library '{plugin['path']}': dlopen: "
                  "symbol not found in flat namespace '___gxx_personality_sj0'").encode() if rejected else b""
        opt = cmd(model + "-opt", [path, "-load-pass-plugin=" + plugin["path"], "-passes=verify",
                  "-disable-output", "/work/opt-diagnostics/loader-control.ll"], int(rejected), stderr=stderr,
                  cwd="/work/opt-diagnostics")
        opt["missing_symbol"] = "___gxx_personality_sj0" if rejected else None
        plain = cli(model + "-plain", case["core_sha256"], obf=False)
        initial = cli(model + "-initial", case["core_sha256"], ok=not rejected, plugin_sha=plugin["sha256"])
        if rejected:
            cache = {fixed["identity_sha256"] + "/artifact": fixed["exe_sha256"],
                     fixed["identity_sha256"] + "/success.json": "e" * 64}
            case["protection"] = {"old_exe_sha256_before": plain["exe_sha256"],
                                  "old_exe_sha256_after": plain["exe_sha256"], "cache_before_files": cache,
                                  "cache_after_files": cache, "no_new_ir_or_bc": True, "no_staging": True}
            cmd(model + "-preserved-run", [initial["argv"][5]], stdout=STDOUT)
        else:
            cli(model + "-repeat", case["core_sha256"], plugin_sha=plugin["sha256"], hit=True)
    write(receipt / "summary.json", data)
    return data


def main():
    workflow = yaml.load(workflow_path.read_text(encoding="utf-8"), Loader=yaml.BaseLoader)
    validate_workflow(workflow)
    for wrong in ({"workflow_dispatch": ""}, {"push": {"branches": ["main"]}}, {"pull_request": ""}):
        reject(lambda: validate_workflow({**workflow, "on": wrong}), str(wrong))
    print("workflow: macos-15 arm64 guard, branch trigger, isolated prepare, bounded always upload")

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
            data = fixture(receipt, status)
            result = verify.verify_pipeline(receipt, REPO)
            assert result["complete"] is (status != "not_run")
            assert result["eh_loader_negative_observed"] is (status == "rejected")
            print(f"synthetic {status}: {result}")

        receipt = root / "rejected"
        data = load(receipt / "summary.json")
        for label, mutate in (
            ("old EXE changed", lambda item: item["candidates"]["sjlj"]["protection"].update(old_exe_sha256_after="0" * 64)),
            ("empty cache", lambda item: item["candidates"]["sjlj"]["protection"].update(cache_before_files={}, cache_after_files={})),
            ("wrong stage", lambda item: item["commands"]["sjlj-initial"].update(stage="tool-digest")),
            ("negative flag removed", lambda item: item.update(eh_loader_negative_observed=False)),
            ("wrong core identity", lambda item: item["commands"]["sjlj-initial"].update(core_sha256="0" * 64)),
            ("candidate build inside CLI work", lambda item: item["commands"]["sjlj-configure"].update(
                cwd="/work/probe-work")),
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

        env = {name.upper() + "_OUTCOME": "success" for name in finalize.OUTCOMES}
        env.update(RUNNER_OS="macOS", RUNNER_ARCH="ARM64", GITHUB_SHA=COMMIT, GITHUB_RUN_ID="1",
                   GITHUB_RUN_ATTEMPT="2")
        verified = verify.verify_pipeline(receipt, REPO)
        write(receipt / "verification.json", dict(verified, evidence_valid=True))
        upload = root / "upload"
        assert finalize.stage(receipt, upload, env)["complete"]
        assert verify.verify_index(upload)["eh_loader_negative_observed"] is True
        imported = subprocess.run([sys.executable, str(MAC / "verify-macos-eh.py"), "--receipt", str(upload),
                                  "--repo", str(REPO), "--artifact"], capture_output=True, text=True, timeout=20)
        assert imported.returncode == 0, imported.stderr
        (upload / "sjlj-initial.stdout.log").write_text("tampered", encoding="utf-8")
        reject(lambda: verify.verify_index(upload), "changed indexed file")

        (partial / "large.log").write_bytes(b"x" * MAX_FILE)
        (partial / "opaque.log").write_bytes(b"-----BEGIN PRIVATE KEY-----\nsynthetic fixture\n")
        (partial / "private.key").write_bytes(b"fake")
        (partial / "plugin.dylib").write_bytes(b"fake")
        bad = root / "bounded-partial"
        ci = finalize.stage(partial, bad, {**env, "PROBE_OUTCOME": "failure", "VERIFY_OUTCOME": "failure"})
        assert not ci["complete"] and ci["omitted_count"] == 4
        assert all(not (bad / name).exists() for name in ("large.log", "opaque.log", "private.key", "plugin.dylib"))
        assert verify.verify_index(bad)["complete"] is False
        empty = root / "empty-build-receipt"
        ci = finalize.stage(root / "missing-raw", empty, {**env, "PREPARE_OUTCOME": "failure"})
        assert not ci["complete"] and verify.verify_index(empty)["complete"] is False
        print("always collection: partial artifacts indexed; private, binary and exact-1MiB inputs omitted")
    print("PASS local contracts. macOS execution: not_run")


if __name__ == "__main__":
    main()
