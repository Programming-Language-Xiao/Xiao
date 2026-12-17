"""Build the frozen xollvm source with two EH models and test real macOS CLI loads."""

import argparse
import importlib.util
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import signal
import subprocess
import sys
import time

from eh_evidence import (CANDIDATES, MANIFEST, RECIPE, SAMPLE, MAX_FILE, POLICY, STDOUT,
                         cache_snapshot, eh_symbol, is_eh_rejection, load, missing_symbol, runner_context, sha,
                         with_plugin, write)


def verify_sources(source, files):
    assert len(files) == len({row["path"] for row in files}) == 282
    for row in files:
        path = source / row["path"]
        assert path.stat().st_size == row["bytes"] and sha(path) == row["sha256"], path


def effective_flags(database, sdk, flag):
    commands = [row for row in load(database) if Path(row["file"]).suffix == ".cpp"]
    assert len(commands) == len({row["file"] for row in commands}) == 51
    assert {"ObfuscationConfig.cpp", "PluginEntry.cpp"} <= {Path(row["file"]).name for row in commands}
    for row in commands:
        argv = shlex.split(row["command"])
        assert Path(argv[0]) == sdk / "bin/clang++"
        selected = [arg for arg in argv if arg in {"-fexceptions", "-fno-exceptions"}]
        assert selected and selected[-1] == "-fexceptions"
        assert [arg for arg in argv if arg in CANDIDATES.values()] == [flag]
        assert "-stdlib=libc++" in argv and "-fno-rtti" not in argv
    return len(commands)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("repo", "root", "sdk"):
        parser.add_argument("--" + key, type=Path, required=True)
    args = parser.parse_args()
    if sys.platform != "darwin" or platform.machine() != "arm64":
        parser.error("real EH execution requires Darwin arm64")
    repo, root, sdk = (path.resolve(strict=True) for path in (args.repo, args.root, args.sdk))
    receipt = root / "raw"
    source = root / "prepare-work/observed-source"
    snapshot = root / "xiao"
    prepare = receipt / "setup/prepare"
    runtime = root / "target/release/libxiao_runtime.a"
    core = root / "target/debug/xiao-core"
    compiled = prepare / "compiled-macos-manifest.json"
    fixed = load(compiled)
    checkout = subprocess.check_output(["git", "-C", str(repo), "rev-parse", "HEAD"], text=True, timeout=20).strip()
    assert checkout == os.environ["GITHUB_SHA"], "prepare and CLI checkout must identify the same commit"
    print(json.dumps({"ci_context": runner_context(os.environ)}), flush=True)
    original_manifest_sha = sha(repo / MANIFEST)
    assert sha(snapshot / MANIFEST) == sha(compiled)
    assert fixed["llvm"] == "23.1.7" and fixed["host"] == "macos-aarch64" and fixed["build_state"] == "ready"
    source_identity = load(repo / RECIPE / "source-identity.json")
    assert load(prepare / "source-identity.json") == source_identity
    files = load(repo / RECIPE / "source-files.json")
    verify_sources(source, files)
    materials = {entry["path"]: entry["sha256"] for entry in fixed["files"]}
    materials[str(runtime)] = sha(runtime)
    assert all(sha(Path(path)) == digest for path, digest in materials.items())
    assert sha(repo / SAMPLE) == sha(snapshot / SAMPLE)
    tool = {entry["role"]: entry["path"] for entry in fixed["files"]}
    assert Path(tool["opt"]) == sdk / "bin/opt"
    assert Path(tool["clang"]).resolve() == (sdk / "bin/clang").resolve()
    bun = shutil.which("bun")
    assert bun
    spec = importlib.util.spec_from_file_location("identity_reader", repo / RECIPE / "probe-cli.py")
    identity_reader = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(identity_reader)

    work = root / "probe-work"
    work.mkdir()
    candidates = root / "candidates"
    candidates.mkdir()
    assert not any((parent / "config.xiao").exists() for parent in (work, *work.parents))
    sample = work / "control.xiao"
    shutil.copyfile(snapshot / SAMPLE, sample)
    output = work / "obfuscated"
    env = dict(os.environ, PATH=str(sdk / "bin") + os.pathsep + os.environ["PATH"],
               CARGO_TARGET_DIR=str(root / "target"), CARGO_BUILD_JOBS="2", CARGO_INCREMENTAL="0")
    cli_env = dict(env, XIAO_HOME=str(work / "home"), XIAO_CORE_PATH=str(core),
                   XIAO_RUNTIME_LIBRARY=str(runtime), XIAO_STDLIB_ROOT=str(snapshot / "stdlib"),
                   XIAO_GLOBAL_CONFIG=str(work / "home/config.xiao"), NO_COLOR="1")
    for role, key in (("clang", "XIAO_CLANG"), ("llvm-as", "XIAO_LLVM_AS"), ("llc", "XIAO_LLC"), ("opt", "XIAO_OPT")):
        cli_env[key] = tool[role]
    summary = {
        "schema_version": 1, "batch": "23C-MACOS-EH", "host": {"system": "Darwin", "arch": "arm64"},
        "commit": checkout, "policy": POLICY, "release_authorized": False,
        "sample_sha256": sha(sample), "template_manifest_sha256": original_manifest_sha,
        "source_archive_sha256": sha(root / "source.tar"),
        "fixed_manifest_sha256": sha(compiled), "source_inventory_sha256": sha(repo / RECIPE / "source-files.json"),
        "source_identity": source_identity, "verified_source_files": len(files), "fixed_materials": materials,
        "runtime": {"path": str(runtime), "sha256": materials[str(runtime)], "bytes": runtime.stat().st_size},
        "baseline": {"status": "not_run"},
        "candidates": {model: {"flag": flag, "status": "not_run"} for model, flag in CANDIDATES.items()},
        "complete": False, "eh_loader_negative_observed": False, "commands": {},
    }

    def save():
        write(receipt / "summary.json", summary)

    def run(label, argv, cwd, run_env, timeout):
        row = {"argv": [str(arg) for arg in argv], "cwd": str(cwd), "timeout_seconds": timeout,
               "stdout": f"{label}.stdout.log", "stderr": f"{label}.stderr.log", "exit": None, "timed_out": False}
        summary["commands"][label] = row
        save()
        start = time.monotonic()
        try:
            with (receipt / row["stdout"]).open("wb") as stdout, (receipt / row["stderr"]).open("wb") as stderr:
                with subprocess.Popen(row["argv"], cwd=cwd, env=run_env, stdout=stdout, stderr=stderr,
                                      start_new_session=True) as proc:
                    try:
                        row["exit"] = proc.wait(timeout)
                    except (subprocess.TimeoutExpired, KeyboardInterrupt) as error:
                        try:
                            os.killpg(proc.pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                        row["exit"] = proc.wait(15)
                        if isinstance(error, KeyboardInterrupt):
                            raise
                        row["timed_out"] = True
        finally:
            row["seconds"] = round(time.monotonic() - start, 3)
            save()
        print(label, row["exit"], row["seconds"], flush=True)
        return row

    def archive_file(src, name):
        if src.stat().st_size < MAX_FILE:
            shutil.copyfile(src, receipt / name)
        else:
            raise ValueError(f"{name} is too large for required receipt")

    def build_core(label):
        row = run(label + "-core", ["cargo", "build", "--locked", "--manifest-path", "core/rust/Cargo.toml",
                  "--config", "profile.dev.package.sha2.opt-level=3",
                  "-p", "xiao-driver", "--bin", "xiao-core", "-j", "2"], snapshot, env, 360)
        if row["exit"] == 0 and not row["timed_out"]:
            return sha(core)

    def cli(label, executable, obfuscate):
        argv = [bun, repo / "cli/ts/src/main.ts", "build", sample, "-o", executable, "-O0", "--json"]
        if obfuscate:
            argv += ["-fla", "--obf-seed", "1"]
        core_sha = sha(core)
        row = run(label, argv, work, cli_env, 330)
        try:
            response = load(receipt / row["stdout"])
        except (ValueError, OSError):
            response = {}
        error = response.get("error") or response
        row.update(code=error.get("code"), stage=error.get("phase"), core_sha256=core_sha,
                   overrides={key: value for key, value in cli_env.items() if key.startswith("XIAO_")
                              and key in {"XIAO_CORE_PATH", "XIAO_RUNTIME_LIBRARY", "XIAO_STDLIB_ROOT", "XIAO_GLOBAL_CONFIG",
                                          "XIAO_HOME", "XIAO_CLANG", "XIAO_LLVM_AS", "XIAO_LLC", "XIAO_OPT"}})
        save()
        return row, response

    def execute(label, executable):
        row = run(label, [executable], work, cli_env, 15)
        assert not row["timed_out"] and row["exit"] == 0
        assert (receipt / row["stdout"]).read_bytes() == STDOUT
        assert (receipt / row["stderr"]).read_bytes() == b""

    def plain(label):
        executable = work / f"{label}-plain"
        row, response = cli(label + "-plain", executable, False)
        assert not row["timed_out"] and row["exit"] == response.get("exit_code") == 0
        execute(label + "-plain-run", executable)
        row["exe_sha256"] = sha(executable)
        save()
        return executable

    def success(label, row, response, core_sha, plugin, hit):
        assert not row["timed_out"] and row["exit"] == response.get("exit_code") == 0
        publication = json.loads(response["value"]["value"])
        assert publication["published"] is True and publication["cache_hit"] is hit
        identity = identity_reader.embedded(output)
        assert identity["core_sha256"] == core_sha and identity["budget_policy"] == POLICY
        assert identity["source_sha256"] == summary["sample_sha256"]
        assert identity["config"]["passes"] == ["fla"] and str(identity["config"]["seed"]) == "1"
        assert any(file["role"] == "plugin" and file["sha256"] == plugin["sha256"]
                   for file in identity["tools"]["files"])
        assert any(item["sha256"] == summary["runtime"]["sha256"]
                   for item in identity["runtime_link_inputs"]["archives"])
        counts = {item["pass"]: sum(func["transformations"] for func in item["functions"])
                  for item in identity["report"]["passes"]}
        assert counts["fla"] > 0
        write(receipt / f"{label}.identity.json", identity)
        execute(label + "-run", output)
        row.update(exe_sha256=sha(output), cache_hit=hit, identity_sha256=publication["identity_sha256"])
        save()
        return identity

    def opt_diagnostic(model, plugin):
        diagnostics = work.parent / "opt-diagnostics"
        diagnostics.mkdir(exist_ok=True)
        ir = diagnostics / "loader-control.ll"
        ir.write_text("define i32 @main() { ret i32 0 }\n", encoding="ascii")
        row = run(model + "-opt", [tool["opt"], f"-load-pass-plugin={plugin}", "-passes=verify",
                  "-disable-output", ir], diagnostics, {"LANG": "C", "HOME": str(diagnostics), "TMPDIR": str(diagnostics),
                                                 "PATH": str(sdk / "bin")}, 60)
        stderr = (receipt / row["stderr"]).read_text(encoding="utf-8", errors="replace")
        row["missing_symbol"] = missing_symbol(stderr, str(plugin))
        return row, stderr

    def inspect_plugin(model, plugin):
        arch = run(model + "-arch", ["/usr/bin/lipo", "-archs", plugin], work, env, 30)
        symbols = run(model + "-symbols", [sdk / "bin/llvm-nm", "--extern-only", plugin], work, env, 30)
        dependencies = run(model + "-dependencies", ["/usr/bin/otool", "-L", plugin], work, env, 30)
        assert all(row["exit"] == 0 and not row["timed_out"] for row in (arch, symbols, dependencies))
        assert (receipt / arch["stdout"]).read_text().split() == ["arm64"]
        lines = (receipt / symbols["stdout"]).read_text(encoding="utf-8").splitlines()
        assert any(line.split()[-2:] in (["T", "_llvmGetPassPluginInfo"], ["W", "_llvmGetPassPluginInfo"])
                   for line in lines), "plugin registration entry is missing"
        undefined = [fields[-1] for line in lines if (fields := line.split()) and len(fields) >= 2
                     and fields[-2] == "U" and eh_symbol(fields[-1])]
        # Candidate dependency names must match the pinned observer's dependency list.
        original = next(row["otool"] for row in load(prepare / "dependencies.json") if row["path"] == tool["plugin"])
        candidate = (receipt / dependencies["stdout"]).read_text(encoding="utf-8")
        current_names, fixed_names = map(dependency_names, (candidate, original))
        return {"path": str(plugin), "sha256": sha(plugin), "bytes": plugin.stat().st_size,
                "arch": "arm64", "undefined_eh_symbols": sorted(undefined),
                "dependencies": current_names, "dependencies_match_fixed": current_names == fixed_names}

    def candidate(model, flag):
        case = summary["candidates"][model]
        wrapper = candidates / f"{model}-wrapper"
        wrapper.mkdir()
        text = ("cmake_minimum_required(VERSION 3.20)\nproject(eh_candidate C CXX)\n"
                f'add_subdirectory("{source.as_posix()}" fixed-source)\n'
                f"target_compile_options(Obfuscator PRIVATE -stdlib=libc++ -fexceptions {flag})\n")
        (wrapper / "CMakeLists.txt").write_text(text, encoding="utf-8")
        (receipt / f"{model}-wrapper.cmake").write_text(text, encoding="utf-8")
        build = candidates / f"{model}-build"
        configured = run(model + "-configure", ["cmake", "-S", wrapper, "-B", build, "-G", "Ninja",
            f"-DLLVM_DIR={sdk / 'lib/cmake/llvm'}", f"-DCMAKE_C_COMPILER={sdk / 'bin/clang'}",
            f"-DCMAKE_CXX_COMPILER={sdk / 'bin/clang++'}", f"-D_AES_CLANG_EXE={sdk / 'bin/clang'}",
            "-DCMAKE_OSX_ARCHITECTURES=arm64", "-DOBF_ENABLE_RDTSC_STRETCH=OFF", "-DCMAKE_BUILD_TYPE=Release",
            "-DCMAKE_EXPORT_COMPILE_COMMANDS=ON"], candidates, env, 90)
        if (build / "CMakeCache.txt").is_file():
            archive_file(build / "CMakeCache.txt", f"{model}-CMakeCache.txt")
        if configured["exit"] != 0 or configured["timed_out"]:
            case.update(status="not_run", stopped_at="configure")
            return
        database = build / "compile_commands.json"
        archive_file(database, f"{model}-compile-commands.json")
        built = run(model + "-build", ["cmake", "--build", build, "--target", "Obfuscator", "--verbose", "-j", "2"],
                    candidates, env, 480)
        verify_sources(source, files)
        try:
            case["cpp_commands"] = effective_flags(database, sdk, flag)
        except AssertionError as error:
            if built["exit"] == 0 and not built["timed_out"]:
                raise
            case["compile_evidence_error"] = (repr(error) or "unexpected compile database")[:4096]
        if built["exit"] != 0 or built["timed_out"]:
            case.update(status="not_run", stopped_at="plugin_build")
            return
        plugins = [path for path in (build / "fixed-source").glob("Obfuscator.*")
                if path.suffix in {".dylib", ".so"} and path.is_file() and not path.is_symlink()]
        assert len(plugins) == 1, plugins
        plugin = plugins[0]
        case["plugin"] = inspect_plugin(model, plugin)
        if not case["plugin"]["dependencies_match_fixed"]:
            case.update(status="failed", error="candidate adds or changes a fixed dependency install name")
            return
        opt, stderr = opt_diagnostic(model, plugin)
        case["independent_opt"] = model + "-opt"

        local = with_plugin(fixed, case["plugin"])
        write(snapshot / MANIFEST, local)
        archive_file(snapshot / MANIFEST, f"{model}-manifest.json")
        case["manifest_sha256"] = sha(snapshot / MANIFEST)
        case["core_sha256"] = build_core(model)
        if case["core_sha256"] is None:
            case.update(status="not_run", stopped_at="core_build")
            return
        old = plain(model)
        shutil.copy2(old, output)
        before, cache_before = sha(output), cache_snapshot(work)
        assert cache_before, "fixed baseline must populate a success cache"
        row, response = cli(model + "-initial", output, True)
        if row["exit"] == 0:
            assert opt["exit"] == 0 and not opt["timed_out"], opt
            first = success(model + "-initial", row, response, case["core_sha256"], case["plugin"], False)
            before_hit = cache_snapshot(work)
            repeat, response = cli(model + "-repeat", output, True)
            assert success(model + "-repeat", repeat, response, case["core_sha256"], case["plugin"], True) == first
            assert row["exe_sha256"] == repeat["exe_sha256"] and cache_snapshot(work) == before_hit
            case["status"] = "success"
            return

        case["protection"] = {
            "old_exe_sha256_before": before, "old_exe_sha256_after": sha(output),
            "cache_before_files": cache_before, "cache_after_files": cache_snapshot(work),
            "no_new_ir_or_bc": not any(work.rglob("*.ll")) and not any(work.rglob("*.bc")),
            "no_staging": not any(work.rglob(".xiao-obf-*")),
        }
        protection = case["protection"]
        assert before == protection["old_exe_sha256_after"]
        assert cache_before == protection["cache_after_files"]
        assert protection["no_new_ir_or_bc"] and protection["no_staging"]
        execute(model + "-preserved-run", output)
        case["status"] = "rejected" if is_eh_rejection(row, opt, stderr, case["plugin"]) and (
            response.get("exit_code") == row["exit"]) else "failed"

    save()
    try:
        assert run("llvm-config", [sdk / "bin/llvm-config", "--version", "--has-rtti", "--cxxflags"],
                   work, env, 30)["exit"] == 0
        config = (receipt / "llvm-config.stdout.log").read_text(encoding="utf-8").splitlines()
        assert config[:2] == ["23.1.7", "YES"] and "-stdlib=libc++" in config[2], config
        baseline = summary["baseline"]
        baseline["core_sha256"] = build_core("fixed")
        assert baseline["core_sha256"]
        plain("fixed")
        row, response = cli("fixed-initial", output, True)
        success("fixed-initial", row, response, baseline["core_sha256"],
                next(entry for entry in fixed["files"] if entry["role"] == "plugin"), False)
        baseline["status"] = "success"
        for model, flag in CANDIDATES.items():
            try:
                candidate(model, flag)
            except (OSError, ValueError, KeyError, TypeError, IndexError, AssertionError, StopIteration) as error:
                summary["candidates"][model].update(status="failed", error=repr(error)[:4096])
            save()
        summary["eh_loader_negative_observed"] = any(
            row["status"] == "rejected" for row in summary["candidates"].values())
        summary["complete"] = (baseline["status"] == "success"
                               and summary["candidates"]["dwarf"]["status"] == "success"
                               and summary["candidates"]["sjlj"]["status"] in {"success", "rejected"})
    finally:
        try:
            verify_sources(source, files)
            assert all(sha(Path(path)) == digest for path, digest in materials.items())
            assert sha(repo / MANIFEST) == original_manifest_sha
            summary["fixed_sources_and_materials_match_before_after"] = True
        except (OSError, AssertionError) as error:
            summary.update(complete=False, fixed_sources_and_materials_match_before_after=False,
                           material_error=repr(error))
        save()
    return 0 if summary["complete"] else 1


def dependency_names(text):
    return [line.strip().split(" (", 1)[0] for line in text.splitlines()[1:] if line.startswith("\t")]


if __name__ == "__main__":
    raise SystemExit(main())
