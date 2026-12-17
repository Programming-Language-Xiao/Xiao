"""Build fixed xollvm with two EH models and exercise the matched core through Bun."""

import argparse
import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import tarfile
import tempfile
import time

REPO = Path(__file__).resolve().parents[6]
HEAD = "462f44d6b2f7af3c9298cfaa8543f1651db499f0"
MANIFEST = Path("core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json")
SOURCE_RECORD = REPO / "docs/DevDocs/assets/23b/entry-20261213"
SAMPLE = REPO / "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/control.xiao"
EXPECTED_RUN = {"exit": 0, "stdout_hex": b"0\n0\n1\n1\n".hex(), "stderr_hex": ""}
EH_SYMBOL = re.compile(r"__gxx_personality_(?:v0|sj0)|_Unwind_\w+|llvmGetPassPluginInfo")
SJLJ_SYMBOL = re.compile(r"__gxx_personality_sj0|_Unwind_SjLj_\w+")


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def write_json(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def verify_sources(root, entries):
    for entry in entries:
        path = root / entry["path"]
        assert path.stat().st_size == entry["bytes"] and sha(path) == entry["sha256"], path


def symbols(path, receipt, label):
    command = ["readelf", "--wide", "--dyn-syms", str(path)]
    raw = subprocess.check_output(command, timeout=30)
    lines = [line for line in raw.decode().splitlines() if EH_SYMBOL.search(line)]
    (receipt / f"{label}-symbols.log").write_text("\n".join(lines) + "\n", encoding="utf-8")
    names = {"defined": [], "undefined": []}
    for line in lines:
        fields = line.split()
        names["undefined" if fields[6] == "UND" else "defined"].append(fields[7].split("@")[0])
    return {"argv": command, "selected_filter": EH_SYMBOL.pattern, **names}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("source", "sdk", "runtime", "receipt"):
        parser.add_argument("--" + key, type=Path, required=True)
    args = parser.parse_args()
    receipt, sdk, runtime, original = (path.resolve() for path in (args.receipt, args.sdk, args.runtime, args.source))
    receipt.mkdir(parents=True)
    manifest_path = REPO / MANIFEST
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    tools = {item["role"]: item["path"] for item in manifest["files"]}
    opt = Path(tools["opt"])
    assert opt == sdk / "bin/opt"
    assert shutil.which("bun")
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location("r8_bounds", SOURCE_RECORD.parent.parent /
        "23c/entry-20261215/r8-bounds/probe-cli.py")
    history = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(history)
    spec = importlib.util.spec_from_file_location("identity_reader", SOURCE_RECORD / "probe-cli.py")
    identity_reader = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(identity_reader)
    entries = json.loads((SOURCE_RECORD / "source-files.json").read_text(encoding="utf-8"))
    assert len(entries) == 282
    materials = {item["path"]: item["sha256"] for item in manifest["files"]}
    materials.update({str(manifest_path): sha(manifest_path), str(runtime): sha(runtime)})
    for name, digest in materials.items():
        assert sha(Path(name)) == digest, name
    verify_sources(original, entries)

    summary = {
        "batch": "23C-EH-PROBE",
        "requested_xiao_head": HEAD,
        "platform": "WSL Linux x86_64",
        "fixed_source": json.loads((SOURCE_RECORD / "source-identity.json").read_text(encoding="utf-8")),
        "source_inventory_sha256": sha(SOURCE_RECORD / "source-files.json"),
        "original_source": str(original),
        "verified_files": len(entries),
        "runtime_and_manifest_files_sha256": materials,
        "sample_sha256": sha(SAMPLE),
        "complete": False,
        "cases": {},
        "commands": [],
    }

    def save():
        write_json(receipt / "summary.json", summary)

    def run(label, argv, cwd, env, timeout):
        stdout_path, stderr_path = (receipt / f"{label}.{stream}.log" for stream in ("stdout", "stderr"))
        row = {"case": label, "argv": [str(arg) for arg in argv], "cwd": str(cwd),
               "timeout_seconds": timeout, "stdout": stdout_path.name, "stderr": stderr_path.name}
        summary["commands"].append(row)
        save()
        started = time.monotonic()
        with stdout_path.open("wb") as stdout, stderr_path.open("wb") as stderr:
            proc = subprocess.Popen(row["argv"], cwd=cwd, env=env, stdout=stdout, stderr=stderr,
                                    start_new_session=True)
            try:
                status = proc.wait(timeout=timeout)
            except (subprocess.TimeoutExpired, KeyboardInterrupt) as error:
                os.killpg(proc.pid, signal.SIGKILL)
                status = proc.wait(timeout=30)
                row["timed_out"] = isinstance(error, subprocess.TimeoutExpired)
                if not row["timed_out"]:
                    raise
            finally:
                row["exit"] = proc.returncode
                row["seconds"] = round(time.monotonic() - started, 3)
                save()
        print(label, status, row["seconds"], flush=True)
        return row

    save()
    temp = tempfile.TemporaryDirectory(prefix="xiao-23c-eh-", dir=Path("/root"))
    work = Path(temp.name)
    try:
        env = dict(os.environ, CARGO_BUILD_JOBS="2", CARGO_PROFILE_DEV_OPT_LEVEL="1",
                   CARGO_TARGET_DIR=str(work / "target"))
        build_env = dict(env, PATH=str(sdk / "bin") + os.pathsep + env["PATH"])
        source = work / "source"
        for entry in entries:
            path = source / entry["path"]
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(original / entry["path"], path)
        verify_sources(source, entries)

        archive = work / "xiao.tar"
        archive_run = run("xiao-archive", ["git", "archive", "--format=tar", f"--output={archive}", HEAD,
                          "--", ".cargo/config.toml", "core/rust", "stdlib"], REPO, env, 120)
        assert archive_run["exit"] == 0 and not archive_run.get("timed_out")
        summary["xiao_git_archive_sha256"] = sha(archive)
        snapshot = work / "xiao"
        snapshot.mkdir()
        with tarfile.open(archive) as tar:
            tar.extractall(snapshot, filter="data")
        archive.unlink()
        isolated_manifest = snapshot / MANIFEST
        assert json.loads(isolated_manifest.read_text(encoding="utf-8")) == manifest

        sdk_result = run("llvm-config", [sdk / "bin/llvm-config", "--version", "--has-rtti", "--cxxflags"],
                         work, build_env, 30)
        assert sdk_result["exit"] == 0
        for label, path in (("opt", opt), ("gcc-unwind", Path("/usr/lib/x86_64-linux-gnu/libgcc_s.so.1")),
                            ("libstdcxx", Path("/usr/lib/x86_64-linux-gnu/libstdc++.so.6"))):
            summary.setdefault("fixed_symbols", {})[label] = symbols(path, receipt, label)
        assert all(not SJLJ_SYMBOL.fullmatch(symbol) for info in summary["fixed_symbols"].values()
                   for symbol in info["defined"])

        cli_dir = work / "cli"
        cli_dir.mkdir()
        sample = cli_dir / "control.xiao"
        shutil.copyfile(SAMPLE, sample)
        cli_env = dict(env, XIAO_HOME=str(cli_dir / "home"), XIAO_RUNTIME_LIBRARY=str(runtime),
                       XIAO_STDLIB_ROOT=str(snapshot / "stdlib"), NO_COLOR="1")
        for role, key in (("clang", "XIAO_CLANG"), ("llvm-as", "XIAO_LLVM_AS"), ("llc", "XIAO_LLC"), ("opt", "XIAO_OPT")):
            cli_env[key] = tools[role]
        ir = work / "loader-control.ll"
        ir.write_text("define i32 @main() { ret i32 0 }\n", encoding="ascii")
        opt_env = {"PATH": str(sdk / "bin"), "LANG": "C", "HOME": str(work), "TMPDIR": str(work)}
        core = work / "target/debug/xiao-core"

        def invoke(case, output, obfuscated):
            argv = [shutil.which("bun"), REPO / "cli/ts/src/main.ts", "build", sample, "-o", output,
                    "-O0", "--json"]
            if obfuscated:
                argv += ["-fla", "--obf-seed", "1"]
            row = run(case, argv, cli_dir, dict(cli_env, XIAO_CORE_PATH=str(core)), 380)
            response = json.loads((receipt / row["stdout"]).read_text(encoding="utf-8"))
            assert row["exit"] == response["exit_code"]
            error = response.get("error") or response
            row.update(code=error.get("code"), stage=error.get("phase"))
            save()
            return row, response

        def execute(case, binary):
            row = run(case, [binary], cli_dir, env, 15)
            return {"exit": row["exit"], "stdout_hex": (receipt / row["stdout"]).read_bytes().hex(),
                    "stderr_hex": (receipt / row["stderr"]).read_bytes().hex()}

        for model in ("dwarf", "sjlj"):
            options = ["-fno-rtti", "-fexceptions", "-D_GLIBCXX_USE_CXX11_ABI=1", f"-f{model}-exceptions"]
            case = {"compile_options": options, "link_options": [], "build": "not_run", "cli": "not_run"}
            summary["cases"][model] = case
            wrapper = work / f"{model}-wrapper"
            wrapper.mkdir()
            wrapper_text = (
                "cmake_minimum_required(VERSION 3.20)\n"
                "project(eh_candidate C CXX)\n"
                f'add_subdirectory("{source}" fixed-source)\n'
                f'target_compile_options(Obfuscator PRIVATE {" ".join(options)})\n'
            )
            (wrapper / "CMakeLists.txt").write_text(wrapper_text, encoding="utf-8")
            (receipt / f"{model}-wrapper.cmake").write_text(wrapper_text, encoding="utf-8")
            build = work / f"{model}-build"
            configured = run(f"{model}-configure", ["cmake", "-S", wrapper, "-B", build, "-G", "Ninja",
                f"-DLLVM_DIR={sdk / 'lib/cmake/llvm'}", f"-DCMAKE_C_COMPILER={sdk / 'bin/clang'}",
                f"-DCMAKE_CXX_COMPILER={sdk / 'bin/clang++'}", f"-D_AES_CLANG_EXE={sdk / 'bin/clang'}",
                "-DOBF_ENABLE_RDTSC_STRETCH=OFF", "-DCMAKE_BUILD_TYPE=Release",
                "-DCMAKE_EXPORT_COMPILE_COMMANDS=ON"], work, build_env, 120)
            if configured["exit"] != 0:
                case["build"] = "configure_failed"
                save()
                continue
            shutil.copyfile(build / "CMakeCache.txt", receipt / f"{model}-CMakeCache.txt")
            commands = json.loads((build / "compile_commands.json").read_text(encoding="utf-8"))
            effective = next(command for command in commands if Path(command["file"]).name == "ObfuscationConfig.cpp")
            assert all(option in effective["command"] for option in options), effective
            case["eh_translation_unit_compile_command"] = effective["command"]
            write_json(receipt / f"{model}-compile-commands.json", commands)
            built = run(f"{model}-build", ["cmake", "--build", build, "--target", "Obfuscator", "--verbose", "-j", "2"],
                        work, build_env, 900)
            plugin = build / "fixed-source/Obfuscator.so"
            if built["exit"] != 0 or not plugin.is_file():
                case["build"] = "failed"
                save()
                continue
            verify_sources(source, entries)
            case.update(build="success", plugin=str(plugin), plugin_bytes=plugin.stat().st_size, plugin_sha256=sha(plugin))
            case["symbols"] = symbols(plugin, receipt, model)
            assert "llvmGetPassPluginInfo" in case["symbols"]["defined"]
            run(f"{model}-elf", ["readelf", "-h", "-d", plugin], work, env, 30)
            diagnostic = run(f"{model}-opt", [opt, f"-load-pass-plugin={plugin}", "-passes=verify", "-disable-output", ir],
                             work, opt_env, 60)
            loader_error = (receipt / diagnostic["stderr"]).read_text(encoding="utf-8")
            missing = re.search(r"undefined symbol: (\w+)", loader_error)
            case["independent_opt"] = {
                "exit": diagnostic["exit"], "timed_out": diagnostic.get("timed_out", False),
                "missing_symbol": missing[1] if missing else None,
                "scope": "loader diagnostic with environment cleared like product opt",
            }

            modified = copy.deepcopy(manifest)
            entry = next(item for item in modified["files"] if item["role"] == "plugin")
            entry.update(path=str(plugin), sha256=case["plugin_sha256"])
            write_json(isolated_manifest, modified)
            shutil.copyfile(isolated_manifest, receipt / f"{model}-manifest.json")
            case["candidate_manifest_sha256"] = sha(isolated_manifest)
            core_build = run(f"{model}-core-build",
                ["cargo", "build", "--locked", "--offline", "--manifest-path", "core/rust/Cargo.toml",
                 "-p", "xiao-driver", "--bin", "xiao-core", "-j", "2"], snapshot, env, 1200)
            if core_build["exit"] != 0:
                case["reason"] = "matched core compilation failed"
                save()
                continue
            case["core_sha256"] = sha(core)
            plain = cli_dir / f"{model}-plain"
            plain_row, _ = invoke(f"{model}-plain", plain, False)
            if plain_row["exit"] != 0:
                case["reason"] = "plain CLI build failed"
                case["cli"] = "failed"
                save()
                continue
            assert execute(f"{model}-plain-run", plain) == EXPECTED_RUN
            output = cli_dir / f"{model}-obfuscated"
            shutil.copy2(plain, output)
            before_hash = sha(output)
            before_cache = history.cache_snapshot(cli_dir)
            row, response = invoke(f"{model}-initial", output, True)
            if row["exit"] != 0:
                protected = {
                    "old_exe_sha256_before": before_hash, "old_exe_sha256_after": sha(output),
                    "old_exe_run": execute(f"{model}-preserved-run", output),
                    "cache_before_files": before_cache,
                    "cache_after_files": history.cache_snapshot(cli_dir),
                    "no_new_ir_or_bc": not any(cli_dir.rglob("*.ll")) and not any(cli_dir.rglob("*.bc")),
                    "no_staging": not any(cli_dir.rglob(".xiao-obf-*")),
                }
                case["protection"] = protected
                assert protected["old_exe_sha256_after"] == before_hash and protected["old_exe_run"] == EXPECTED_RUN
                assert protected["cache_before_files"] == protected["cache_after_files"]
                assert protected["no_new_ir_or_bc"] and protected["no_staging"]
                eh_rejection = (
                    (row["exit"], row["code"], row["stage"]) in {
                        (2, "X11-CLI-OBF-004", "obfuscation"), (2, "X11-CLI-OBF-005", "obfuscation")
                    }
                    and not diagnostic.get("timed_out")
                    and missing is not None and SJLJ_SYMBOL.fullmatch(missing[1])
                    and missing[1] in case["symbols"]["undefined"]
                )
                case["cli"] = "rejected" if eh_rejection else "failed"
                case["eh_loader_rejection_observed"] = bool(eh_rejection)
                save()
                continue

            for attempt, hit in (("initial", False), ("repeat", True)):
                if hit:
                    row, response = invoke(f"{model}-{attempt}", output, True)
                assert row["exit"] == 0
                publication = json.loads(response["value"]["value"])
                assert publication["cache_hit"] is hit and publication["published"]
                identity = identity_reader.embedded(output)
                assert identity["core_sha256"] == case["core_sha256"]
                assert any(file["role"] == "plugin" and file["sha256"] == case["plugin_sha256"]
                           for file in identity["tools"]["files"])
                counts = {item["pass"]: sum(func["transformations"] for func in item["functions"])
                          for item in identity["report"]["passes"]}
                assert counts["fla"] > 0
                assert execute(f"{model}-{attempt}-run", output) == EXPECTED_RUN
                row.update(cache_hit=hit, exe_sha256=sha(output), identity_sha256=publication["identity_sha256"],
                           transformations=counts)
                write_json(receipt / f"{model}-{attempt}.identity.json", identity)
                cache = history.cache_snapshot(cli_dir)
                if hit:
                    assert row["exe_sha256"] == first_sha and identity == first_identity and cache == first_cache
                else:
                    first_sha, first_identity, first_cache = row["exe_sha256"], identity, cache
                save()
            case["cli"] = "success"
            case["eh_loader_rejection_observed"] = False
            save()

        verify_sources(original, entries)
        verify_sources(source, entries)
        assert all(sha(Path(name)) == digest for name, digest in materials.items())
        assert all(
            case.get("build") == "success" and case.get("cli") in ("success", "rejected")
            for case in summary["cases"].values()
        ), summary["cases"]
        assert summary["cases"]["dwarf"]["cli"] == "success", summary["cases"]["dwarf"]
        assert summary["cases"]["sjlj"]["cli"] == "rejected"
        assert summary["cases"]["sjlj"].get("eh_loader_rejection_observed") is True
        summary.update(complete=True, fixed_sources_and_materials_match_before_after=True)
    finally:
        temp.cleanup()
        summary["cleanup"] = {"work": str(work), "removed": not work.exists()}
        save()
    assert all(path.stat().st_size < 1024 * 1024 for path in receipt.iterdir() if path.is_file())


if __name__ == "__main__":
    main()
