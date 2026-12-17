"""Verify actual CLI logs, matched candidate identities and bounded macOS EH artifacts."""

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import shlex
import subprocess
import sys

from eh_evidence import (CANDIDATES, MANIFEST, RECIPE, SAMPLE, MAX_FILE, MAX_FILES, MAX_TOTAL,
                         POLICY, STDOUT, eh_symbol, is_eh_rejection, load, missing_symbol,
                         sha, text_evidence_error, with_plugin, write)


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, ensure_ascii=False,
                                     separators=(",", ":")).encode("utf-8")).hexdigest()


def git_blob(repo, commit, path):
    return subprocess.check_output(["git", "-C", str(repo), "show", f"{commit}:{path.as_posix()}"], timeout=20)


def verify_pipeline(receipt, repo):
    data = load(receipt / "summary.json")
    assert data["schema_version"] == 1 and data["batch"] == "23C-MACOS-EH"
    assert data["host"] == {"system": "Darwin", "arch": "arm64"}
    assert re.fullmatch(r"[a-f0-9]{40}", data["commit"])
    assert data["policy"] == POLICY and data["release_authorized"] is False
    def tracked(path):
        return git_blob(repo, data["commit"], path)

    assert data["sample_sha256"] == hashlib.sha256(tracked(SAMPLE)).hexdigest()
    assert data["template_manifest_sha256"] == hashlib.sha256(tracked(MANIFEST)).hexdigest()
    assert data["source_inventory_sha256"] == hashlib.sha256(tracked(RECIPE / "source-files.json")).hexdigest()
    archive_sha = (receipt / "setup/source-tar.sha256").read_text(encoding="utf-8").split()[0]
    assert re.fullmatch(r"[a-f0-9]{64}", archive_sha) and data["source_archive_sha256"] == archive_sha
    source_identity = json.loads(tracked(RECIPE / "source-identity.json"))
    assert data["source_identity"] == source_identity and data["verified_source_files"] == source_identity["files"] == 282
    prepare = receipt / "setup/prepare"
    assert load(prepare / "source-identity.json") == source_identity
    manifest = prepare / "compiled-macos-manifest.json"
    assert data["fixed_manifest_sha256"] == sha(manifest)
    fixed = load(manifest)
    assert fixed["build_state"] == "ready" and fixed["host"] == "macos-aarch64" and fixed["llvm"] == "23.1.7"
    assert fixed["source_commit"] == source_identity["commit"]
    assert fixed["source_tree"] == source_identity["baseline_tree"]
    assert fixed["source_manifest_sha256"] == source_identity["manifest_sha256"]
    assert fixed["applied_content_tree_sha256"] == source_identity["applied_content_tree_sha256"]
    assert fixed["patches"] == json.loads(tracked(MANIFEST))["patches"]
    assert len(fixed["link_directories"]) == 1 and fixed["link_directories"][0].endswith(".sdk/usr/lib")
    tool = {entry["role"]: entry["path"] for entry in fixed["files"]}
    assert sum(entry["role"] == "plugin" for entry in fixed["files"]) == 1
    runtime = data["runtime"]
    materials = {entry["path"]: entry["sha256"] for entry in fixed["files"]}
    assert data["fixed_materials"] == {**materials, runtime["path"]: runtime["sha256"]}
    commands = data["commands"]

    def command(label, exit_code=None):
        row = commands[label]
        assert row["stdout"] == f"{label}.stdout.log" and row["stderr"] == f"{label}.stderr.log"
        for stream in ("stdout", "stderr"):
            assert (receipt / row[stream]).is_file()
        assert row["timed_out"] is False and type(row["exit"]) is int and row["seconds"] >= 0
        if exit_code is not None:
            assert row["exit"] == exit_code, (label, row["exit"])
        return row

    def ran(label, executable):
        row = command(label, 0)
        assert row["argv"] == [executable]
        assert (receipt / row["stdout"]).read_bytes() == STDOUT
        assert (receipt / row["stderr"]).read_bytes() == b""

    def cli(label, *, obfuscated):
        row = command(label)
        argv = row["argv"]
        assert Path(argv[0]).name == "bun" and argv[1].endswith("/cli/ts/src/main.ts") and argv[2] == "build"
        work = PurePosixPath(row["cwd"])
        assert work.name == "probe-work" and argv[3] == str(work / "control.xiao") and argv[4] == "-o"
        assert PurePosixPath(argv[5]).parent == work
        assert argv[6:] == ["-O0", "--json"] + (["-fla", "--obf-seed", "1"] if obfuscated else [])
        assert row["overrides"]["XIAO_CORE_PATH"] == str(PurePosixPath(row["cwd"]).parent / "target/debug/xiao-core")
        assert row["overrides"]["XIAO_RUNTIME_LIBRARY"] == runtime["path"]
        for role, key in (("clang", "XIAO_CLANG"), ("llvm-as", "XIAO_LLVM_AS"),
                          ("llc", "XIAO_LLC"), ("opt", "XIAO_OPT")):
            assert row["overrides"][key] == tool[role]
        result = load(receipt / row["stdout"])
        assert result["exit_code"] == row["exit"]
        return row, result

    def plain(label, core):
        row, result = cli(label + "-plain", obfuscated=False)
        assert row["exit"] == 0 and result["type"] == "result" and result["operation"] == "build"
        assert row["core_sha256"] == core
        assert re.fullmatch(r"[a-f0-9]{64}", row["exe_sha256"])
        ran(label + "-plain-run", row["argv"][5])
        return row["exe_sha256"]

    def success(label, core, plugin, hit):
        row, result = cli(label, obfuscated=True)
        assert row["exit"] == 0 and result["type"] == "result" and result["operation"] == "build"
        assert row["core_sha256"] == core
        published = json.loads(result["value"]["value"])
        identity = load(receipt / f"{label}.identity.json")
        assert published["published"] is True and published["cache_hit"] is row["cache_hit"] is hit
        assert published["identity_sha256"] == digest(identity) == row["identity_sha256"]
        assert identity["core_sha256"] == core and identity["budget_policy"] == POLICY
        assert identity["source_sha256"] == data["sample_sha256"]
        assert identity["config"]["passes"] == ["fla"] and str(identity["config"]["seed"]) == "1"
        assert any(entry["role"] == "plugin" and entry["sha256"] == plugin for entry in identity["tools"]["files"])
        assert any(entry["sha256"] == runtime["sha256"] for entry in identity["runtime_link_inputs"]["archives"])
        counts = {item["pass"]: sum(func["transformations"] for func in item["functions"])
                  for item in identity["report"]["passes"]}
        assert counts["fla"] > 0
        assert re.fullmatch(r"[a-f0-9]{64}", row["exe_sha256"])
        ran(label + "-run", row["argv"][5])
        return row["exe_sha256"], identity

    assert data["baseline"]["status"] == "success"
    command("fixed-core", 0)
    core = data["baseline"]["core_sha256"]
    plain("fixed", core)
    fixed_exe, fixed_identity = success("fixed-initial", core, materials[tool["plugin"]], False)
    cli_work = PurePosixPath(commands["fixed-initial"]["cwd"])
    assert cli_work.name == "probe-work"
    candidate_root = cli_work.parent / "candidates"

    def built_candidate(model, *, build=True):
        configure = command(model + "-configure", 0)
        assert PurePosixPath(configure["cwd"]) == candidate_root
        argv = configure["argv"]
        assert argv[argv.index("-S") + 1] == str(candidate_root / (model + "-wrapper"))
        output = str(candidate_root / (model + "-build"))
        assert argv[argv.index("-B") + 1] == output
        assert "-DCMAKE_OSX_ARCHITECTURES=arm64" in argv
        if build:
            row = command(model + "-build", 0)
            assert row["argv"] == ["cmake", "--build", output, "--target", "Obfuscator", "--verbose", "-j", "2"]

    statuses = {}
    assert set(data["candidates"]) == set(CANDIDATES)
    for model, flag in CANDIDATES.items():
        case = data["candidates"][model]
        statuses[model] = status = case["status"]
        assert case["flag"] == flag
        if status == "not_run":
            stopped = {"configure": "configure", "plugin_build": "build", "core_build": "core"}[case["stopped_at"]]
            label = f"{model}-{stopped}"
            row = commands[label]
            assert row["stdout"] == f"{label}.stdout.log" and row["stderr"] == f"{label}.stderr.log"
            assert (receipt / row["stdout"]).is_file() and (receipt / row["stderr"]).is_file()
            assert type(row["exit"]) is int and (row["exit"] != 0 or row["timed_out"] is True)
            assert all(f"{model}-{phase}" not in commands for phase in ("plain", "initial", "repeat"))
            if case["stopped_at"] in {"plugin_build", "core_build"}:
                built_candidate(model, build=case["stopped_at"] == "core_build")
                if case.get("compile_evidence_error"):
                    assert case["stopped_at"] == "plugin_build"
                    assert (receipt / f"{model}-compile-commands.json").is_file()
                else:
                    check_compile_flags(receipt / f"{model}-compile-commands.json", flag,
                                        case["cpp_commands"], PurePosixPath(tool["opt"]).parent / "clang++")
            continue
        if status == "failed":
            # Preserve the measured row and errors; a failed test cannot establish coverage.
            continue
        assert status in {"success", "rejected"}
        built_candidate(model)
        command(model + "-core", 0)
        plugin = case["plugin"]
        assert PurePosixPath(plugin["path"]).parent == candidate_root / (model + "-build") / "fixed-source"
        core_sha = case["core_sha256"]
        assert plugin["arch"] == "arm64" and plugin["dependencies_match_fixed"] is True
        names = [entry["otool"] for entry in load(prepare / "dependencies.json") if entry["path"] == tool["plugin"]]
        assert len(names) == 1 and plugin["dependencies"] == dependency_names(names[0])
        entry = receipt / f"{model}-manifest.json"
        assert sha(entry) == case["manifest_sha256"]
        assert load(entry) == with_plugin(fixed, plugin)
        assert re.fullmatch(r"[a-f0-9]{64}", plugin["sha256"]) and plugin["bytes"] > 0
        arch = command(model + "-arch", 0)
        assert arch["argv"][1:] == ["-archs", plugin["path"]]
        assert (receipt / arch["stdout"]).read_text().split() == ["arm64"]
        symbols = command(model + "-symbols", 0)
        assert symbols["argv"][1:] == ["--extern-only", plugin["path"]]
        rows = [line.split() for line in (receipt / symbols["stdout"]).read_text(encoding="utf-8").splitlines()]
        assert any(row[-2:] in (["T", "_llvmGetPassPluginInfo"], ["W", "_llvmGetPassPluginInfo"]) for row in rows)
        undefined = sorted(row[-1] for row in rows if len(row) >= 2 and row[-2] == "U" and eh_symbol(row[-1]))
        assert undefined == plugin["undefined_eh_symbols"]
        dependencies = command(model + "-dependencies", 0)
        assert dependencies["argv"][1:] == ["-L", plugin["path"]]
        assert dependency_names((receipt / dependencies["stdout"]).read_text(encoding="utf-8")) == plugin["dependencies"]
        check_compile_flags(receipt / f"{model}-compile-commands.json", flag, case["cpp_commands"],
                            PurePosixPath(tool["opt"]).parent / "clang++")

        assert case["independent_opt"] == model + "-opt"
        opt = command(model + "-opt")
        assert opt["argv"][:4] == [tool["opt"], f"-load-pass-plugin={plugin['path']}", "-passes=verify", "-disable-output"]
        diagnostic_work = cli_work.parent / "opt-diagnostics"
        assert opt["cwd"] == str(diagnostic_work) and opt["argv"][4:] == [str(diagnostic_work / "loader-control.ll")]
        stderr = (receipt / opt["stderr"]).read_text(encoding="utf-8", errors="replace")
        assert opt["missing_symbol"] == missing_symbol(stderr, plugin["path"])
        plain_sha = plain(model, core_sha)
        if status == "success":
            assert opt["exit"] == 0
            assert success(model + "-initial", core_sha, plugin["sha256"], False) == success(
                model + "-repeat", core_sha, plugin["sha256"], True)
        else:
            row, result = cli(model + "-initial", obfuscated=True)
            assert row["core_sha256"] == core_sha and result["type"] == "error"
            assert row["code"] == result["error"]["code"] and row["stage"] == result["error"]["phase"]
            assert is_eh_rejection(row, opt, stderr, plugin)
            protection = case["protection"]
            assert re.fullmatch(r"[a-f0-9]{64}", protection["old_exe_sha256_before"])
            assert protection["old_exe_sha256_before"] == protection["old_exe_sha256_after"] == plain_sha
            assert protection["cache_before_files"] == protection["cache_after_files"]
            fixed_key = digest(fixed_identity)
            assert protection["cache_before_files"][fixed_key + "/artifact"] == fixed_exe
            assert re.fullmatch(r"[a-f0-9]{64}", protection["cache_before_files"][fixed_key + "/success.json"])
            assert protection["no_new_ir_or_bc"] is True and protection["no_staging"] is True
            assert f"{model}-repeat" not in commands
            ran(model + "-preserved-run", row["argv"][5])

    assert data["eh_loader_negative_observed"] is any(status == "rejected" for status in statuses.values())
    complete = (data.get("fixed_sources_and_materials_match_before_after") is True
                and statuses["dwarf"] == "success" and statuses["sjlj"] in {"success", "rejected"})
    assert data["complete"] is complete
    return {"complete": complete, "candidate_statuses": statuses,
            "eh_loader_negative_observed": data["eh_loader_negative_observed"]}


def check_compile_flags(path, flag, count, compiler):
    rows = [row for row in load(path) if Path(row["file"]).suffix == ".cpp"]
    assert len(rows) == len({row["file"] for row in rows}) == count == 51
    assert {"ObfuscationConfig.cpp", "PluginEntry.cpp"} <= {Path(row["file"]).name for row in rows}
    for row in rows:
        argv = shlex.split(row["command"])
        assert PurePosixPath(argv[0]) == compiler
        assert [arg for arg in argv if arg in CANDIDATES.values()] == [flag]
        assert "-stdlib=libc++" in argv and "-fno-rtti" not in argv
        assert [arg for arg in argv if arg in {"-fexceptions", "-fno-exceptions"}][-1] == "-fexceptions"


def dependency_names(text):
    return [line.strip().split(" (", 1)[0] for line in text.splitlines()[1:] if line.startswith("\t")]


def verify_index(receipt):
    files = {}
    total = count = 0
    for path in receipt.rglob("*"):
        assert not path.is_symlink() and not any(part.startswith(".") for part in path.relative_to(receipt).parts), path
        if path.is_dir():
            continue
        assert path.is_file() and path.stat().st_size < MAX_FILE, path
        data = path.read_bytes()
        count += 1
        total += len(data)
        assert count <= MAX_FILES and total <= MAX_TOTAL
        assert text_evidence_error(path, data) is None, path
        name = path.relative_to(receipt).as_posix()
        if name != "index.json":
            files[name] = {"path": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
    index = load(receipt / "index.json")
    assert index["schema_version"] == 1
    assert index["files"] == [files[name] for name in sorted(files)]
    assert len(files) + 1 <= MAX_FILES and sum(row["bytes"] for row in files.values()) + (
        receipt / "index.json").stat().st_size <= MAX_TOTAL
    ci = load(receipt / "ci.json")
    assert ci["schema_version"] == 1 and ci["release_authorized"] is False
    assert type(ci["complete"]) is bool and type(ci["eh_loader_negative_observed"]) is bool
    omitted = load(receipt / "omitted.json")
    assert ci["omitted_count"] == omitted["count"] >= len(omitted["files"])
    assert set(ci["outcomes"]) == {"prepare", "build", "probe", "verify"}
    return ci


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--artifact", action="store_true", help="also verify CI metadata and the artifact file index")
    args = parser.parse_args()
    if args.artifact and args.output and args.output.resolve().is_relative_to(args.receipt.resolve()):
        parser.error("put import verification outside the indexed receipt")
    verification = {"schema_version": 1, "complete": False, "evidence_valid": False, "release_authorized": False}
    try:
        ci = verify_index(args.receipt) if args.artifact else None
        if ci is not None and not (args.receipt / "summary.json").is_file():
            assert not ci["complete"]
            verification["reason"] = "partial CI receipt without a probe summary"
        else:
            result = verify_pipeline(args.receipt, args.repo)
            if ci is not None:
                saved = load(args.receipt / "verification.json") if (args.receipt / "verification.json").is_file() else {}
                if ci["complete"]:
                    assert result["complete"] and saved.get("complete") is True and saved.get("evidence_valid") is True
                    assert ci["omitted_count"] == 0
                    assert saved["candidate_statuses"] == result["candidate_statuses"]
                    assert ci["eh_loader_negative_observed"] is saved["eh_loader_negative_observed"] is (
                        result["eh_loader_negative_observed"])
                    assert ci["sha"] == load(args.receipt / "summary.json")["commit"]
                    assert ci["runner"] == {"os": "macOS", "arch": "ARM64"}
                    assert all(value == "success" for value in ci["outcomes"].values())
                elif ci["eh_loader_negative_observed"]:
                    assert result["eh_loader_negative_observed"]
                    assert saved.get("eh_loader_negative_observed") is True and saved.get("evidence_valid") is True
                result["complete"] = result["complete"] and ci["complete"]
            verification.update(result)
        verification["evidence_valid"] = True
    except (OSError, ValueError, AssertionError, KeyError, TypeError, IndexError, subprocess.SubprocessError) as error:
        verification["error"] = repr(error)
        print(verification["error"], file=sys.stderr)
    if args.output:
        write(args.output, verification)
    print(json.dumps(verification))
    return 0 if verification["complete"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
