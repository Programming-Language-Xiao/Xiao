"""Run a fixed Windows baseline and any complete EH candidates through the actual Bun CLI."""

import argparse
import copy
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile

sys.dont_write_bytecode = True


def module(path):
    spec = importlib.util.spec_from_file_location(path.stem, path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


build = module(Path(__file__).resolve().with_name("probe-build.py"))
REPO = build.REPO
identity_reader = module(REPO / build.RECIPE / "probe-cli.py")
EXPECTED = b"0\n0\n1\n1\n"
POLICY = "23c-128x-64MiB-300s-1GiB-v1"
BASELINE_RECEIPT = REPO / "docs/DevDocs/assets/23c/entry-20261215/r8-revalidate-v2/windows-cli-retry/summary.json"
BASELINE_SOURCE = "87bbf683a1b3c31bed6d058ca668ba03e7d21a94"


def show_cache(work):
    cache = work / ".xiao-cache/xiao.obfuscation.v1"
    return {path.relative_to(cache).as_posix(): build.sha(path) for path in sorted(cache.rglob("*")) if path.is_file()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("build", "fixed-core", "runtime", "receipt"):
        parser.add_argument("--" + key, required=True, type=Path)
    parser.add_argument("--vcvars", type=Path, required=True)
    args = parser.parse_args()
    if os.name != "nt":
        parser.error("requires Windows")
    build.verify_checkout()
    compiler_receipt = build.load(args.build)
    assert compiler_receipt["complete"] and compiler_receipt["fixed_inputs_unchanged"]
    work = Path(compiler_receipt["work"]).resolve(strict=True)
    runtime = args.runtime.resolve(strict=True)
    baseline_core = args.fixed_core.resolve(strict=True)
    receipt = args.receipt.resolve()
    receipt.mkdir(parents=True)
    assert receipt != args.build.parent.resolve() and not receipt.is_relative_to(work)
    runtime_sha, fixed_core_sha = build.sha(runtime), build.sha(baseline_core)
    historical = build.load(BASELINE_RECEIPT)
    assert fixed_core_sha == historical["core_sha256"] and runtime_sha == historical["runtime_sha256"]
    subprocess.run(["git", "-C", str(REPO), "diff", "--quiet", BASELINE_SOURCE, build.HEAD,
                    "--", "core/rust", ".cargo/config.toml", "stdlib", "cli/ts"], check=True, timeout=30)
    manifest = build.load(REPO / build.MANIFEST)
    materials = {row["path"]: row["sha256"] for row in manifest["files"]}
    assert materials == compiler_receipt["manifest_materials"]
    manifest_sha = build.sha(REPO / build.MANIFEST)
    assert manifest_sha == compiler_receipt["workspace_manifest_sha256"]
    build.verify_materials(materials)
    by_role = {row["role"]: row for row in manifest["files"] if row["role"] != "dependency"}
    fixed_plugin = by_role["plugin"]
    sdk = Path(compiler_receipt["sdk"])
    vcvars = args.vcvars.resolve(strict=True)
    cmd = Path(os.environ["SystemRoot"]) / "System32/cmd.exe"
    assert not any(char in str(vcvars) for char in '%!&|<>"\n\r')
    vc_command = f'"{cmd}" /d /c call "{vcvars}" -arch=x64 -host_arch=x64 >nul && set'
    setup_env = dict(os.environ)
    installer = Path("C:/Program Files (x86)/Microsoft Visual Studio/Installer")
    if (installer / "vswhere.exe").is_file():
        setup_env["PATH"] = str(installer) + os.pathsep + setup_env["PATH"]
    vc_setup = subprocess.run(vc_command, executable=cmd, env=setup_env, timeout=90, capture_output=True)
    (receipt / "vsdevcmd.stderr.log").write_bytes(vc_setup.stderr)
    vc_setup.check_returncode()
    detected = vc_setup.stdout.decode("mbcs")
    native_env = dict(line.split("=", 1) for line in detected.splitlines() if "=" in line and not line.startswith("="))
    settings = {key.upper(): value for key, value in native_env.items()}
    assert settings.get("VSCMD_ARG_TGT_ARCH") == "x64" and settings.get("LIB"), vcvars
    link = shutil.which("link.exe", path=settings["PATH"])
    assert link and "VC\\Tools\\MSVC" in link, link
    expected_imports = pe_imports(args.build.parent / "fixed-plugin-pe.stdout.log")
    pinned_names = {Path(path).name.lower() for path in materials}
    candidate_names = [key for key, row in compiler_receipt["candidates"].items() if row["plugin_build"] == "success"]
    data = {"batch": "23C-WIN-EH", "requested_head": build.HEAD, "checkout": build.verify_checkout(),
            "compiler_receipt_sha256": build.sha(args.build), "runtime_sha256": runtime_sha,
            "fixture_runtime": str(runtime), "original_manifest_sha256": manifest_sha,
            "fixed_core_sha256": fixed_core_sha, "fixed_core_source": BASELINE_SOURCE,
            "fixed_plugin_sha256": fixed_plugin["sha256"],
            "sample_sha256": build.sha(REPO / build.CONTROL),
            "vsdevcmd": str(vcvars), "native_linker": {"path": link, "sha256": build.sha(Path(link))},
            "complete": False, "baseline": {"status": "not_run"}, "candidates": {}, "commands": {}}

    def save():
        build.write(receipt / "summary.json", data)

    # Inspect the exact paths used by the real CLI, separately from CMake/IR diagnostics.
    cli = work / "cli"
    diagnostic = work / "opt-diagnostic"
    cli.mkdir()
    diagnostic.mkdir()
    assert not any((parent / "config.xiao").exists() for parent in (cli, *cli.parents))
    sample = cli / "control.xiao"
    shutil.copyfile(REPO / build.CONTROL, sample)
    assert sample.read_bytes() == build.git_blob(build.CONTROL)
    bun = shutil.which("bun")
    assert bun
    env = dict(settings, CARGO_BUILD_JOBS="2", CARGO_INCREMENTAL="0",
               CARGO_PROFILE_DEV_OPT_LEVEL="1", PYTHONDONTWRITEBYTECODE="1",
               XIAO_HOME=str(cli / "home"), XIAO_GLOBAL_CONFIG=str(cli / "home/config.xiao"),
               XIAO_RUNTIME_LIBRARY=str(runtime), XIAO_STDLIB_ROOT=str(REPO / "stdlib"), NO_COLOR="1")
    for role, key in (("clang", "XIAO_CLANG"), ("llvm-as", "XIAO_LLVM_AS"), ("llc", "XIAO_LLC"), ("opt", "XIAO_OPT")):
        env[key] = by_role[role]["path"]
    ir = diagnostic / "loader-control.ll"
    ir.write_text("define i32 @main() { ret i32 0 }\n", encoding="ascii")
    opt_env = {"PATH": str(sdk / "bin") + ";C:/Windows/System32",
               "SystemRoot": "C:/Windows", "WINDIR": "C:/Windows", "TEMP": str(diagnostic), "TMP": str(diagnostic)}

    def invoke(label, argv, cwd=cli, run_env=env, limit=380):
        return build.run(receipt, work / "streams", data["commands"], save, label, argv, cwd, run_env, limit)

    def out(row, stream="stdout"):
        assert not row[stream]["truncated"], row
        return (receipt / row[stream]["file"]).read_bytes()

    def run_exe(label, executable):
        row = invoke(label, [executable], limit=15)
        return {"exit": row["exit"], "stdout_hex": out(row).hex(), "stderr_hex": out(row, "stderr").hex()}

    expected_run = {"exit": 0, "stdout_hex": EXPECTED.hex(), "stderr_hex": ""}

    def compile_cli(label, core, executable, obfuscated):
        argv = [bun, REPO / "cli/ts/src/main.ts", "build", sample, "-o", executable, "-O0", "--json"]
        if obfuscated:
            argv += ["-fla", "--obf-seed", "1"]
        row = invoke(label, argv, run_env={**env, "XIAO_CORE_PATH": str(core)})
        response = json.loads(out(row))
        assert response["exit_code"] == row["exit"], row
        error = response.get("error") or response
        row.update(code=error.get("code"), stage=error.get("phase"), core_sha256=build.sha(core),
                   core=str(core), runtime=str(runtime), opt=env["XIAO_OPT"])
        save()
        return row, response

    def assert_success(label, executable, row, response, core_sha, plugin_sha, hit):
        assert build.ok(row), row
        published = json.loads(response["value"]["value"])
        assert published["published"] is True and published["cache_hit"] is hit
        identity = identity_reader.embedded(executable)
        assert identity["source_sha256"] == data["sample_sha256"]
        assert identity["core_sha256"] == core_sha and identity["budget_policy"] == POLICY
        assert identity["config"]["passes"] == ["fla"] and str(identity["config"]["seed"]) == "1"
        assert [item["sha256"] for item in identity["tools"]["files"] if item["role"] == "plugin"] == [plugin_sha]
        assert runtime_sha in {archive["sha256"] for archive in identity["runtime_link_inputs"]["archives"]}
        counts = {item["pass"]: sum(func["transformations"] for func in item["functions"])
                  for item in identity["report"]["passes"]}
        assert counts["fla"] > 0
        json_path = receipt / (label + ".identity.json")
        build.write(json_path, identity)
        assert json_path.stat().st_size < build.MAX_FILE
        row.update(cache_hit=hit, identity_sha256=published["identity_sha256"], exe_sha256=build.sha(executable),
                   transformations=counts, run=run_exe(label + "-run", executable))
        assert row["run"] == expected_run
        save()
        return identity

    def plain(label, core, executable):
        row, _ = compile_cli(label, core, executable, False)
        assert build.ok(row), row
        row["exe_sha256"] = build.sha(executable)
        row["run"] = run_exe(label + "-run", executable)
        assert row["run"] == expected_run
        save()

    save()
    try:
        fixed_output = cli / "fixed.exe"
        fixed_plain = cli / "fixed-plain.exe"
        plain("fixed-plain", baseline_core, fixed_plain)
        row, response = compile_cli("fixed-initial", baseline_core, fixed_output, True)
        assert_success("fixed-initial", fixed_output, row, response, fixed_core_sha, fixed_plugin["sha256"], False)
        assert show_cache(cli)
        data["baseline"]["status"] = "success"
        save()
        if candidate_names:
            snapshot = work / "xiao"
            archive = work / "xiao.tar"
            row = invoke("xiao-archive", ["git", "-C", REPO, "-c", "core.autocrlf=false", "-c", "core.eol=lf",
                         "archive", "--format=tar", f"--output={archive}", build.HEAD,
                         "--", ".cargo/config.toml", "core/rust", "stdlib"], work, limit=120)
            assert build.ok(row)
            data["xiao_archive_sha256"] = build.sha(archive)
            snapshot.mkdir()
            with tarfile.open(archive) as tar:
                tar.extractall(snapshot, filter="data")
            archive.unlink()
            snapshot_manifest = snapshot / build.MANIFEST
            assert build.load(snapshot_manifest) == manifest

        for name, compiled in compiler_receipt["candidates"].items():
            case = {"status": "not_run", "plugin_build": compiled["plugin_build"]}
            data["candidates"][name] = case
            if name not in candidate_names:
                case["stopped_at"] = compiled["stopped_at"]
                save()
                continue
            plugin = Path(compiled["dll"]).resolve(strict=True)
            plugin_sha = build.sha(plugin)
            assert plugin_sha == compiled["dll_sha256"]
            case.update(plugin_sha256=plugin_sha, plugin=str(plugin), dll_bytes=compiled["dll_bytes"])
            pe = compiler_receipt["commands"][name + "-plugin-pe"]["stdout"]["file"]
            imports = pe_imports(args.build.parent / pe)
            case["additional_imports"] = sorted(set(imports) - set(expected_imports))
            assert all(library in pinned_names or library.startswith(("api-ms-win-", "ext-ms-win-"))
                       or library in {"kernel32.dll", "ntdll.dll", "ucrtbase.dll", "msvcrt.dll"}
                       for library in case["additional_imports"]), case
            opt = invoke(name + "-opt", [by_role["opt"]["path"], f"-load-pass-plugin={plugin}",
                         "-passes=verify", "-disable-output", ir], diagnostic, opt_env, 60)
            case["independent_opt"] = name + "-opt"
            case["independent_opt_exit"] = opt["exit"]
            opt_error = out(opt, "stderr").decode("utf-8", errors="replace")
            names = re.findall(r"(__gxx_personality_\w+|_Unwind_\w+)", opt_error)
            case["named_eh_symbols_in_opt_error"] = sorted(set(names))
            local = copy.deepcopy(manifest)
            next(row for row in local["files"] if row["role"] == "plugin").update(path=plugin.as_posix(), sha256=plugin_sha)
            build.write(snapshot_manifest, local)
            candidate_manifest = receipt / (name + "-manifest.json")
            shutil.copyfile(snapshot_manifest, candidate_manifest)
            case["candidate_manifest_sha256"] = build.sha(candidate_manifest)
            build_env = {**env, "CARGO_TARGET_DIR": str(work / "target")}
            row = invoke(name + "-core", ["cargo", "build", "--locked", "--offline", "--manifest-path",
                         "core/rust/Cargo.toml", "-p", "xiao-driver", "--bin", "xiao-core", "-j", "2"],
                         snapshot, build_env, 1200)
            if not build.ok(row):
                case["stopped_at"] = "candidate_core_build"
                save()
                continue
            core = work / "target/debug/xiao-core.exe"
            core_sha = build.sha(core)
            case["core_sha256"] = core_sha
            executable = cli / (name + ".exe")
            plain_target = cli / (name + "-plain.exe")
            plain(name + "-plain", core, plain_target)
            shutil.copy2(plain_target, executable)
            old_sha, cache = build.sha(executable), show_cache(cli)
            row, response = compile_cli(name + "-initial", core, executable, True)
            if build.ok(row):
                assert build.ok(opt), opt
                first = assert_success(name + "-initial", executable, row, response, core_sha, plugin_sha, False)
                cached = show_cache(cli)
                repeat, response = compile_cli(name + "-repeat", core, executable, True)
                assert first == assert_success(name + "-repeat", executable, repeat, response, core_sha, plugin_sha, True)
                assert row["exe_sha256"] == repeat["exe_sha256"] and cached == show_cache(cli)
                case["status"] = "success"
            else:
                after = show_cache(cli)
                protection = {"old_exe_sha256_before": old_sha, "old_exe_sha256_after": build.sha(executable),
                              "cache_before": cache, "cache_after": after,
                              "old_exe_run": run_exe(name + "-preserved-run", executable),
                              "no_ir_or_bc": not any(cli.rglob("*.ll")) and not any(cli.rglob("*.bc")),
                              "no_staging": not any(cli.rglob(".xiao-obf-*"))}
                assert old_sha == protection["old_exe_sha256_after"] and cache == after
                assert protection["old_exe_run"] == expected_run and protection["no_ir_or_bc"] and protection["no_staging"]
                case["protection"] = protection
                case["status"] = "rejected" if (row["exit"], row["code"], row["stage"]) in (
                    (2, "X11-CLI-OBF-004", "obfuscation"), (2, "X11-CLI-OBF-005", "obfuscation")) else "failed"
                case["eh_loader_negative_observed"] = bool(case["status"] == "rejected" and not build.ok(opt)
                    and not opt["timed_out"] and "Could not load library" in opt_error and names
                    and any(symbol in (args.build.parent / pe).read_text(encoding="utf-8") for symbol in names))
            save()
        data["complete"] = all(data["candidates"][name]["status"] in {"success", "rejected"} for name in candidate_names)
        data["eh_loader_negative_observed"] = any(case.get("eh_loader_negative_observed") is True
                                                  for case in data["candidates"].values())
    finally:
        build.verify_materials(materials)
        build.verify_materials(compiler_receipt["candidate_compiler_and_link_materials"])
        assert manifest_sha == build.sha(REPO / build.MANIFEST) and runtime_sha == build.sha(runtime)
        build.verify_source(Path(compiler_receipt["original_source"]), json.loads(build.git_blob(build.RECIPE / "source-files.json")))
        data["fixed_inputs_unchanged"] = True
        save()
    return 0 if data["complete"] else 1


def pe_imports(path):
    return [name.lower() for name in re.findall(r"(?mi)^  Name: ([^\r\n]+\.dll)\r?$", path.read_text(encoding="utf-8"))]


if __name__ == "__main__":
    raise SystemExit(main())
