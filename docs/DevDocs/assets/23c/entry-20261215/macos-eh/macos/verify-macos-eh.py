"""Verify actual CLI logs, matched candidate identities and bounded macOS EH artifacts."""

import argparse
from functools import cache, partial
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import shlex
import subprocess
import sys

from eh_evidence import (CANDIDATES, MANIFEST, RECIPE, SAMPLE, MAX_FILE, MAX_FILES, MAX_TOTAL,
                         POLICY, STDOUT, eh_symbol, is_eh_rejection, load, missing_symbol,
                         private_material, sha, text_evidence_error, with_plugin, write)

FIRST_IMPORT = "a68f4a2922d4c104d51f0b11a2c50ed0ca7aaed7"
FIRST_RECEIPT = Path("docs/DevDocs/assets/23c/entry-20261215/macos-eh/macos-eh-v1")
FIRST_RUN_SHA = "2fd3e01f8259367117aae8e62cf4f789232e8edc"
FIRST_RUN_ID = "50091427118"
UPSTREAM = Path("docs/DevDocs/assets/23a-ollvm/entry-20261213-fix2")
ARCHIVE_INPUTS = (
    ".cargo/config.toml", "core/rust", "stdlib", SAMPLE,
    *(RECIPE / name for name in (
        "prepare-macos-product.py", "prepare-observer.py", "source-identity.json", "source-files.json",
        "xollvm-observation.patch", "macos-formula-closure.json", "macos-lld-source.json",
        "manifest-history/macos-before-fix3.json",
    )),
    *(UPSTREAM / name for name in ("macos/brew-llvm.json", "source/files.json", "xollvm-cmake.patch")),
)
OUTCOMES = {"prepare", "build", "probe", "verify"}


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, ensure_ascii=False,
                                     separators=(",", ":")).encode("utf-8")).hexdigest()


def git_blob(repo, commit, path):
    return subprocess.check_output(["git", "-C", str(repo), "show", f"{commit}:{path.as_posix()}"], timeout=20)


@cache
def source_archive_sha(repo, commit):
    argv = ["git", "-C", str(repo), "-c", "core.autocrlf=false", "-c", "core.eol=lf",
            "archive", "--format=tar", commit, "--", *(PurePosixPath(path).as_posix() for path in ARCHIVE_INPUTS)]
    return hashlib.sha256(subprocess.check_output(argv, timeout=30)).hexdigest()


def cargo_finished(path, profile):
    log = re.sub(r"\x1b\[[\d;]*m", "", path.read_text(encoding="utf-8"))
    return bool(re.search(rf"(?m)^\s*Finished `{profile}` profile \[.+\] target\(s\) in ", log))


def verify_prepare(receipt, data, tracked):
    prepare = receipt / "setup/prepare"
    tools_log = (receipt / "setup/tools.log").read_text(encoding="utf-8").splitlines()
    assert tools_log[0] == data["commit"], "summary commit differs from the runner's git rev-parse"
    host = load(prepare / "host.json")
    assert host["uname"] == tools_log[1] and re.fullmatch(r"Darwin .+ arm64", host["uname"])
    assert host["os"].splitlines() == tools_log[2:5]
    assert re.fullmatch(r"ProductName:\s+macOS", tools_log[2])
    assert re.fullmatch(r"ProductVersion:\s+15(?:\.\d+)+", tools_log[3])
    assert host["xcode"].splitlines() == tools_log[5:7]
    assert host["sdk"] == tools_log[7] and host["sdk"].endswith(".sdk")

    inventory = tracked(RECIPE / "source-files.json")
    assert inventory == (prepare / "source-files.json").read_bytes()
    files = json.loads(inventory)
    identity = json.loads(tracked(RECIPE / "source-identity.json"))
    assert len(files) == len({row["path"] for row in files}) == data["verified_source_files"] == identity["files"] == 282
    content_tree = "".join(f"{row['path']}\0{row['sha256']}\n" for row in files).encode()
    assert hashlib.sha256(content_tree).hexdigest() == identity["applied_content_tree_sha256"]
    assert hashlib.sha256(inventory).hexdigest() == data["source_inventory_sha256"] == identity["manifest_sha256"]
    assert identity == data["source_identity"] == load(prepare / "source-identity.json")
    materialization = load(prepare / "materialization-identity.json")
    assert materialization["commit"] == identity["commit"] and materialization["final_identity"] == identity
    assert materialization["strict_apply"] is True and materialization["ignore_whitespace"] is False
    patches = []
    for number, path in enumerate((UPSTREAM / "xollvm-cmake.patch", RECIPE / "xollvm-observation.patch"), 1):
        blob = tracked(path)
        applied = blob.replace(b"\r\n", b"\n")
        assert applied == (prepare / f"{number}-apply.patch").read_bytes()
        patches.append({"path": path.name, "archived_sha256": hashlib.sha256(blob).hexdigest(),
                        "lf_application_sha256": hashlib.sha256(applied).hexdigest()})
    assert materialization["patches"] == patches
    assert (prepare / "xollvm-observation.patch").read_bytes() == tracked(RECIPE / "xollvm-observation.patch")

    manifest_path = prepare / "compiled-macos-manifest.json"
    assert data["fixed_manifest_sha256"] == host["manifest_sha256"] == sha(manifest_path)
    fixed = load(manifest_path)
    assert fixed["build_state"] == "ready" and fixed["host"] == "macos-aarch64" and fixed["llvm"] == "23.1.7"
    assert fixed["source_commit"] == identity["commit"] and fixed["source_tree"] == identity["baseline_tree"]
    assert fixed["source_manifest_sha256"] == identity["manifest_sha256"]
    assert fixed["applied_content_tree_sha256"] == identity["applied_content_tree_sha256"]
    template = json.loads(tracked(MANIFEST))
    for key in ("schema_version", "llvm", "host", "abi", "manifest_variant", "parameters_version", "patches"):
        assert fixed[key] == template[key], key
    assert fixed["patches"] == [patch["archived_sha256"] for patch in patches]
    assert fixed["link_directories"] == [host["sdk"] + "/usr/lib"]
    startup = load(prepare / "startup-object-probe.json")
    assert startup["sdk"] == host["sdk"] and startup["sdk"] + "/usr/lib" == fixed["link_directories"][0]
    for key in ("link_inputs_before", "link_inputs_after"):
        assert fixed[key] == startup[key] == [
            row["path"] for row in startup["probes"] if row["placement"] == key and row["exists"]
        ]
    resolv = host["sdk"] + "/usr/lib/libresolv.tbd"
    assert fixed["http_link_inputs"] == ([resolv] if load(prepare / "tapi-samples.json").get(resolv) else [])

    pinned_closure = tracked(RECIPE / "macos-formula-closure.json")
    assert pinned_closure == (prepare / "fixed-runtime-formula-closure.json").read_bytes()
    closure_sha = hashlib.sha256(pinned_closure).hexdigest()
    scope = load(prepare / "brew-dependency-scope.json")
    assert scope["runtime_formula_closure_verified"] is True and scope["frozen_closure_sha256"] == closure_sha
    closure = json.loads(pinned_closure)
    formulae = closure["formulae"]
    tag = closure["bottle_tag"]
    packages = load(prepare / "brew-dependency-formulae.json")
    roots = load(prepare / "dependency-roots.json")
    assert sorted(scope["checked_formulae"]) == sorted(formulae) == sorted(packages) == sorted(
        row["formula"] for row in roots)
    fixed_roots = {}
    for row in roots:
        name = row["formula"]
        pin = formulae[name]
        for key in ("version", "revision", "bottle_sha256", "source_sha256"):
            assert row[key] == pin[key], (name, key)
        keg = pin["version"] + (f"_{pin['revision']}" if pin["revision"] else "")
        fixed_roots[name] = root = PurePosixPath(row["path"])
        assert root.is_absolute() and (root.parent.name, root.name) == (name, keg)
        formula, = packages[name]["info"]["formulae"]
        assert formula["name"] == name and formula["versions"]["stable"] == pin["version"]
        assert formula["revision"] == pin["revision"] and formula["urls"]["stable"]["checksum"] == pin["source_sha256"]
        assert formula["bottle"]["stable"]["files"][tag]["sha256"] == pin["bottle_sha256"]
        assert sorted(formula["dependencies"]) == sorted(pin["dependencies"])
        assert set(pin["dependencies"]) <= set(packages[name]["brew_deps"]) <= formulae.keys()
        assert any(item["version"] == keg and item["poured_from_bottle"] is True for item in formula["installed"])
        if name in {"llvm", "lld"}:
            assert formula == load(prepare / f"brew-{name}.json")["formulae"][0]
    old_brew = json.loads(tracked(UPSTREAM / "macos/brew-llvm.json"))["formulae"][0]
    assert host["bottle"] == old_brew["bottle"]["stable"]["files"][tag]
    assert host["bottle"]["sha256"] == formulae["llvm"]["bottle_sha256"]

    materials = {entry["path"]: entry["sha256"] for entry in fixed["files"]}
    assert len(materials) == len(fixed["files"]) and all(
        PurePosixPath(path).is_absolute() and re.fullmatch(r"[a-f0-9]{64}", digest)
        for path, digest in materials.items())
    tools = {entry["role"]: entry for entry in fixed["files"]}
    assert tools["formula-closure"]["sha256"] == closure_sha
    before_build = load(prepare / "observer-tools-before-build.json")
    assert {**before_build, "build_state": "ready", "files": fixed["files"]} == fixed
    assert before_build["files"] == [row for row in fixed["files"] if row["role"] not in {"plugin", "dependency"}]
    linker = load(prepare / "linker-identity.json")
    assert (linker["path"], linker["sha256"]) == (tools["linker"]["path"], tools["linker"]["sha256"])
    assert linker["source"] == json.loads(tracked(RECIPE / "macos-lld-source.json"))
    dependencies = load(prepare / "dependencies.json")
    assert len(dependencies) == len({row["path"] for row in dependencies})
    assert {row["path"]: row["sha256"] for row in dependencies} == {
        entry["path"]: entry["sha256"] for entry in fixed["files"]
        if entry["role"] not in {"formula-closure", "sdk-config"}
    }
    for row in dependencies:
        assert row["otool"].splitlines()[0] == row["path"] + ":"
        names = [name for name in dependency_names(row["otool"])
                 if not name.startswith(("/usr/lib/", "/System/Library/"))]
        assert names == [dep["install_name"] for dep in row["resolved_dependencies"]]
        for dep in row["resolved_dependencies"]:
            assert materials.get(dep["path"]) == dep["sha256"]
            assert PurePosixPath(dep["path"]).is_relative_to(fixed_roots[dep["owner"]])
    return fixed


def verify_pipeline(receipt, repo):
    data = load(receipt / "summary.json")
    assert data["schema_version"] == 1 and data["batch"] == "23C-MACOS-EH"
    assert data["host"] == {"system": "Darwin", "arch": "arm64"}
    assert re.fullmatch(r"[a-f0-9]{40}", data["commit"])
    assert data["policy"] == POLICY and data["release_authorized"] is False
    assert data.get("evidence_valid", True) is True
    tracked = partial(git_blob, repo, data["commit"])

    assert data["sample_sha256"] == hashlib.sha256(tracked(SAMPLE)).hexdigest()
    assert data["template_manifest_sha256"] == hashlib.sha256(tracked(MANIFEST)).hexdigest()
    archive_sha = (receipt / "setup/source-tar.sha256").read_text(encoding="utf-8").split()[0]
    assert data["source_archive_sha256"] == archive_sha == source_archive_sha(repo, data["commit"])
    prepare = receipt / "setup/prepare"
    fixed = verify_prepare(receipt, data, tracked)
    tool = {entry["role"]: entry["path"] for entry in fixed["files"]}
    assert sum(entry["role"] == "plugin" for entry in fixed["files"]) == 1
    runtime = data["runtime"]
    assert type(runtime["bytes"]) is int and runtime["bytes"] > 0 and re.fullmatch(r"[a-f0-9]{64}", runtime["sha256"])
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

    def core_built(label, core_sha):
        assert re.fullmatch(r"[a-f0-9]{64}", core_sha), label
        row = command(label + "-core", 0)
        assert row["argv"] == ["cargo", "build", "--locked", "--manifest-path", "core/rust/Cargo.toml",
                               "--config", "profile.dev.package.sha2.opt-level=3",
                               "-p", "xiao-driver", "--bin", "xiao-core", "-j", "2"]
        assert row["cwd"] == str(PurePosixPath(runtime["path"]).parents[2] / "xiao")
        assert cargo_finished(receipt / row["stderr"], "dev"), label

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

    def success(label, core, manifest, hit):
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
        tools_identity = identity["tools"]
        assert [(entry["role"], entry["sha256"]) for entry in tools_identity["files"]] == [
            (entry["role"], entry["sha256"]) for entry in manifest["files"]
        ], "embedded fixed materials or candidate plugin differ from the build manifest"
        for key in ("abi", "applied_content_tree_sha256", "host", "llvm", "manifest_variant", "parameters_version",
                    "patches", "source_commit", "source_manifest_sha256", "source_tree"):
            assert tools_identity[key] == manifest[key], key
        assert identity["target"] == "triple=aarch64-apple-darwin;pointer_width=64;endian=Little;format=MachO"
        assert any(entry["sha256"] == runtime["sha256"] for entry in identity["runtime_link_inputs"]["archives"])
        counts = {item["pass"]: sum(func["transformations"] for func in item["functions"])
                  for item in identity["report"]["passes"]}
        assert counts["fla"] > 0
        assert re.fullmatch(r"[a-f0-9]{64}", row["exe_sha256"])
        ran(label + "-run", row["argv"][5])
        return row["exe_sha256"], identity

    host = load(prepare / "host.json")
    llvm_config = command("llvm-config", 0)
    assert llvm_config["argv"] == [tool["sdk-tool"], "--version", "--has-rtti", "--cxxflags"]
    assert (receipt / llvm_config["stdout"]).read_text(encoding="utf-8").splitlines() == [
        "23.1.7", "YES", host["llvm_config"]
    ]
    assert cargo_finished(receipt / "setup/runtime-build.log", "release"), "Runtime build log"
    assert data["baseline"]["status"] == "success"
    core = data["baseline"]["core_sha256"]
    core_built("fixed", core)
    plain("fixed", core)
    fixed_exe, fixed_identity = success("fixed-initial", core, fixed, False)
    cli_work = PurePosixPath(commands["fixed-initial"]["cwd"])
    assert cli_work.name == "probe-work"
    assert runtime["path"] == str(cli_work.parent / "target/release/libxiao_runtime.a")
    for suffix in ("before", "after"):
        placement = "link_inputs_" + suffix
        startup_hashes = [row["sha256"] for row in load(prepare / "startup-object-probe.json")["probes"]
                          if row["placement"] == placement and row["exists"]]
        assert [row["sha256"] for row in fixed_identity["runtime_link_inputs"][suffix]] == startup_hashes
    candidate_root = cli_work.parent / "candidates"

    def built_candidate(model, *, build=True):
        configure = command(model + "-configure", 0)
        assert PurePosixPath(configure["cwd"]) == candidate_root
        argv = configure["argv"]
        assert argv[argv.index("-S") + 1] == str(candidate_root / (model + "-wrapper"))
        output = str(candidate_root / (model + "-build"))
        assert argv[argv.index("-B") + 1] == output
        assert "-DCMAKE_OSX_ARCHITECTURES=arm64" in argv
        row = commands[model + "-build"]
        assert row["cwd"] == str(candidate_root)
        assert row["argv"] == ["cmake", "--build", output, "--target", "Obfuscator", "--verbose", "-j", "2"]
        if build:
            row = command(model + "-build", 0)
            log = (receipt / row["stdout"]).read_text(encoding="utf-8")
            assert re.search(r"\[\d+/\d+\].+ -o fixed-source/Obfuscator\.(?:dylib|so)\s", log), model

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
            assert not any(name.startswith(f"{model}-{phase}") for name in commands
                           for phase in ("plain", "initial", "repeat", "preserved"))
            if case["stopped_at"] == "plugin_build":
                assert not any(f"{model}-{phase}" in commands for phase in ("arch", "symbols", "opt", "core"))
                if not row["timed_out"]:
                    assert re.search(r"ninja: build stopped:|(?:fatal )?error:",
                                     (receipt / row["stdout"]).read_text(encoding="utf-8")
                                     + (receipt / row["stderr"]).read_text(encoding="utf-8")), model
            if case["stopped_at"] in {"plugin_build", "core_build"}:
                built_candidate(model, build=case["stopped_at"] == "core_build")
                if case.get("compile_evidence_error"):
                    assert case["stopped_at"] == "plugin_build"
                    assert (receipt / f"{model}-compile-commands.json").is_file()
                else:
                    check_compile_flags(receipt / f"{model}-compile-commands.json", flag,
                                        case["cpp_commands"], PurePosixPath(tool["opt"]).parent / "clang++")
            continue
        assert status in {"success", "rejected"}
        built_candidate(model)
        plugin = case["plugin"]
        assert PurePosixPath(plugin["path"]).parent == candidate_root / (model + "-build") / "fixed-source"
        core_sha = case["core_sha256"]
        core_built(model, core_sha)
        assert plugin["arch"] == "arm64" and plugin["dependencies_match_fixed"] is True
        names = [entry["otool"] for entry in load(prepare / "dependencies.json") if entry["path"] == tool["plugin"]]
        assert len(names) == 1 and plugin["dependencies"] == dependency_names(names[0])
        entry = receipt / f"{model}-manifest.json"
        assert sha(entry) == case["manifest_sha256"]
        candidate_manifest = load(entry)
        assert candidate_manifest == with_plugin(fixed, plugin)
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
            initial = success(model + "-initial", core_sha, candidate_manifest, False)
            assert initial == success(model + "-repeat", core_sha, candidate_manifest, True)
            assert initial[1]["runtime_link_inputs"] == fixed_identity["runtime_link_inputs"]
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
    assert data["fixed_sources_and_materials_match_before_after"] is True
    complete = statuses["dwarf"] == "success" and statuses["sjlj"] in {"success", "rejected"}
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
    index_path = receipt / "index.json"
    assert index_path.is_file() and not index_path.is_symlink() and index_path.stat().st_size < MAX_FILE
    index_bytes = index_path.read_bytes()
    assert text_evidence_error(index_path, index_bytes) is None
    index = json.loads(index_bytes)
    assert index["schema_version"] == 1
    indexed_names = {row["path"] for row in index["files"]}
    files = {}
    total = count = 0
    for path in receipt.rglob("*"):
        assert not path.is_symlink() and not any(part.startswith(".") for part in path.relative_to(receipt).parts), path
        if path.is_dir():
            continue
        assert path.is_file() and path.stat().st_size < MAX_FILE, path
        data = index_bytes if path == index_path else path.read_bytes()
        count += 1
        total += len(data)
        assert count <= MAX_FILES and total <= MAX_TOTAL
        name = path.relative_to(receipt).as_posix()
        if name == "README.md" and name not in indexed_names:
            # The in-repo import note is outside the original receipt.
            assert not private_material(path, data) and b"\0" not in data, path
            data.decode("utf-8")
            continue
        assert text_evidence_error(path, data) is None, path
        if name != "index.json":
            files[name] = {"path": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
    assert index["files"] == [files[name] for name in sorted(files)]
    ci = load(receipt / "ci.json")
    assert ci["schema_version"] == 1 and ci["release_authorized"] is False
    assert ci["workflow"] == "OLLVM 23 isolated macOS arm64 EH probe"
    assert ci["repository"] == "Programming-Language-Xiao/Xiao"
    if ci["run_id"] == FIRST_RUN_ID:
        assert ci["event"] == "push", "first run was a push event"
    else:
        assert ci["event"] in ("push", "workflow_dispatch")
    assert ci["ref"] == "refs/heads/codex/23a-ollvm-probe"
    assert type(ci["complete"]) is bool and type(ci["eh_loader_negative_observed"]) is bool
    omitted = load(receipt / "omitted.json")
    assert ci["omitted_count"] == omitted["count"] >= len(omitted["files"])
    assert set(ci["outcomes"]) == OUTCOMES
    return ci


def verify_artifact(receipt, repo):
    ci = verify_index(receipt)
    assert (receipt / "summary.json").is_file(), "probe summary required to verify artifact evidence"
    result = verify_pipeline(receipt, repo)
    data = load(receipt / "summary.json")
    assert ci["sha"] == data["commit"], "CI SHA differs from probe/runner HEAD"
    assert ci["runner"] == {"os": "macOS", "arch": "ARM64"}, "CI runner differs from Darwin arm64 host"
    assert ci["image"]["os"] == "macos15" and re.fullmatch(r"\d{8}\.\d+\.\d+", ci["image"]["version"])
    for key in ("run_id", "run_attempt"):
        assert re.fullmatch(r"[1-9]\d*", ci[key])
    work = PurePosixPath(data["commands"]["fixed-initial"]["cwd"]).parent
    assert work.name == f"23c-macos-eh-{ci['run_id']}-{ci['run_attempt']}"
    assert (receipt / "setup/source-tar.sha256").read_text(encoding="utf-8").split()[1] == str(work / "source.tar")

    probe_lines = (receipt / "probe.stdout.log").read_text(encoding="utf-8").splitlines()
    if ci["sha"] == FIRST_RUN_SHA:
        # The first runner emitted its image only in ci.json.
        original = json.loads(git_blob(repo, FIRST_IMPORT, FIRST_RECEIPT / "ci.json"))
        for key in ("sha", "run_id", "run_attempt", "runner", "image", "workflow", "repository", "ref", "event"):
            assert ci[key] == original[key], f"original imported CI {key} differs"
    if probe_lines and probe_lines[0].startswith("{"):
        context = json.loads(probe_lines.pop(0))
        assert context == {"ci_context": {key: ci[key] for key in ("sha", "runner", "image")}}, "runner context differs"
    else:
        assert ci["sha"] == FIRST_RUN_SHA, "probe runner context is missing"

    observed_commands = {}
    for line in probe_lines:
        label, code, seconds = line.split()
        assert label not in observed_commands
        observed_commands[label] = (int(code), float(seconds))
    assert observed_commands == {
        label: (row["exit"], row["seconds"]) for label, row in data["commands"].items()
    }, "probe stdout and command receipt disagree"
    assert (receipt / "verification.json").is_file(), "saved verification is missing"
    saved = load(receipt / "verification.json")
    expected = {"schema_version": 1, "evidence_valid": True, "release_authorized": False, **result}
    assert digest(saved) == digest(expected), "saved verification differs from replay"
    assert digest(load(receipt / "verify.stdout.log")) == digest(saved), "saved verification differs from verifier stdout"
    assert (receipt / "verify.stderr.log").read_bytes() == b""
    assert ci["omitted_count"] == 0 and load(receipt / "omitted.json") == {"count": 0, "files": []}
    outcome = "success" if result["complete"] else "failure"
    assert ci["outcomes"] == {"prepare": "success", "build": "success", "probe": outcome, "verify": outcome}
    assert ci["complete"] is result["complete"] and ci["eh_loader_negative_observed"] is (
        result["eh_loader_negative_observed"])
    return result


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
        verify = verify_artifact if args.artifact else verify_pipeline
        verification.update(verify(args.receipt, args.repo))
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
