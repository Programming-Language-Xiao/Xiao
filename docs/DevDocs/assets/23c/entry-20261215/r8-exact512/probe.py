"""Collect real Bun CLI evidence against the isolated WSL candidate."""

import argparse
import base64
import errno
import io
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile

from framework import ASSET, BATCH, HEAD, HERE, REPO, capture as common, checks, prepare

CASES = ("baseline-miss", "baseline-hit", "exact-512mib", "exact-512mib-hit", "fla-over")
EXACT = CASES[2:4]
TRACED = CASES[2:]
STREAMS = ("stdout.log", "stderr.log", "run.stdout.log", "run.stderr.log")
SOURCE_FILES = (*common.SOURCE_FILES, "core/rust/crates/xiao-codegen-llvm/src/toolchain.rs")
RUNTIME_COPY = "r8-runtime.a"
PADDING = "r8-padding.o"
SCRIPT = f"INPUT ( {RUNTIME_COPY} {PADDING} )\n".encode()
ASSEMBLY = b'.section .note.GNU-stack,"",@progbits\n'
PRELOAD = f"{ASSET}/request-id.ts"
REQUEST_ENV = "XIAO_R8_EXACT512_REQUEST_ID"
CLI_ARCHIVE = (*prepare.ARCHIVE_ARGS[:-3], "cli/ts", "package.json", "bun.lock")
CLI_PACKAGES = {
    "ansi-regex": "6.3.0", "emoji-regex": "10.6.0", "get-east-asian-width": "1.7.0",
    "string-width": "7.2.0", "strip-ansi": "7.2.0",
}
NOT_RUN = {
    "link_input_nodes_4096": "Optional allowed-side boundary omitted in favor of the -fla byte-budget control.",
    "link_script_depth_32": "Optional allowed-side boundary omitted in favor of the -fla byte-budget control.",
    "link_script_tokens_16384": "Optional allowed-side boundary omitted in favor of the -fla byte-budget control.",
    "windows_macos_cli": "CLI measurements require the isolated WSL Linux candidate.",
    "rss_hard_limit": "Periodic sampling measures a peak lower bound.",
}
SCHEMA = 2

require = prepare.require
sha = prepare.sha
put = common.put


def cli_snapshot(run=None):
    raw = prepare.git(*CLI_ARCHIVE)
    with tarfile.open(fileobj=io.BytesIO(raw), mode="r:") as archive:
        members = archive.getmembers()
        require(len({member.name for member in members}) == len(members), "duplicate CLI archive path")
        require(all(member.isdir() or member.isfile() for member in members), "non-file CLI archive member")
        files = {member.name: archive.extractfile(member).read() for member in members if member.isfile()}
        require(prepare.CLI in files and all(b"\r" not in value for name, value in files.items()
                if Path(name).suffix in (".ts", ".json", ".xiao", ".lock")), "CLI archive is not canonical LF")
        if run is not None:
            destination = run / "cli-source"
            archive.extractall(destination, filter="data")
            preload = destination / PRELOAD
            preload.parent.mkdir(parents=True)
            preload.write_bytes((HERE / "request-id.ts").read_bytes())
            require(all((destination / name).read_bytes() == value for name, value in files.items()),
                    "CLI snapshot differs from Git")
    return {"argv": list(CLI_ARCHIVE), "sha256": sha(raw), "bytes": len(raw),
            "files": len(files), "entry_sha256": sha(files[prepare.CLI]), "line_endings": "LF"}


def package_tree(path):
    entries = {}
    for child in sorted(path.rglob("*")):
        require(not child.is_symlink() and (child.is_file() or child.is_dir()), "unexpected CLI dependency entry")
        if child.is_file():
            entries[child.relative_to(path).as_posix()] = child.read_bytes()
    return {"files": len(entries), "bytes": sum(map(len, entries.values())),
            "sha256": sha(common.rust_json({name: sha(raw) for name, raw in entries.items()}))}


def cli_dependencies(run=None):
    lock = prepare.repo_blob("bun.lock")
    found = {}
    for name, version in CLI_PACKAGES.items():
        require(f'"{name}@{version}"'.encode() in lock, "package version differs from pinned Bun lock")
        relative = f"node_modules/.bun/{name}@{version}/node_modules/{name}"
        source = REPO / relative
        package = prepare.unique_json((source / "package.json").read_bytes())
        require((package["name"], package["version"]) == (name, version), "installed CLI package differs")
        row = package_tree(source)
        if run is not None:
            target = run / "cli-source/node_modules" / name
            shutil.copytree(source, target)
            require(package_tree(target) == row, "copied CLI dependency differs")
        found[name] = row | {"origin": relative, "version": version}
    return found


def budget_plan(run, manifest, prep, fixed):
    root, work = f"{run}/link-root", f"{run}/cli"
    by_path = {row["path"]: row["bytes"] for row in fixed}
    startup = manifest["link_inputs_before"] + manifest["link_inputs_after"]
    native_names = [next(name for name in (f"lib{lib}.so", f"lib{lib}.a") if name in prepare.NATIVE_INPUTS)
                    for lib in checks.NATIVE_STATIC_LIB_NAMES]
    script = {"path": f"{work}/exact-runtime.a", "bytes": len(SCRIPT)}
    runtime = {"path": f"{root}/{RUNTIME_COPY}", "bytes": by_path[prepare.RUNTIME]}
    native = [{"path": f"{root}/{name}", "bytes": prep["private_root"][name]["bytes"]} for name in native_names]
    objects = [{"path": path, "bytes": by_path[path]} for path in startup]
    require(not manifest["link_inputs"], "unexpected fixed explicit plan input")
    padding = {"path": f"{root}/{PADDING}",
               "bytes": prepare.LIMIT - sum(row["bytes"] for row in [script, runtime, *native, *objects])}
    graph = [script, runtime, padding, *native, *objects]
    inventory = sorted([runtime, padding, *native], key=lambda row: row["path"])
    return {"graph": graph, "inventory": inventory, "graph_bytes": sum(row["bytes"] for row in graph),
            "inventory_bytes": sum(row["bytes"] for row in inventory), "graph_nodes": len(graph),
            "script_tokens": 5, "script_depth": 2}


def case_command(run, case, manifest, plan):
    work = f"{run}/cli"
    argv = [prepare.BUN, "--preload", f"{run}/cli-source/{PRELOAD}",
            f"{run}/cli-source/{prepare.CLI}", *common.BUILD_ARGS]
    runtime = prepare.RUNTIME
    paths = []
    if case in EXACT:
        runtime = plan["graph"][0]["path"]
        linker = next(entry["path"] for entry in manifest["files"] if entry["role"] == "linker")
        paths = [common.core_path(run), linker, *(item["path"] for item in plan["graph"])]
    elif case == "fla-over":
        argv[argv.index("-sub")] = "-fla"
        runtime = f"{work}/fla-over.o"
        paths = [common.core_path(run), runtime]
    launched = argv
    if paths:
        filters = [arg for path in paths for arg in ("-P", path)]
        launched = [*common.tracer(run), "-ff", "-qq", "-ttt", "-T", "-s", "0", "-y",
                    "-e", f"trace={common.TRACE_SYSCALLS}", "-e", "signal=none", *filters,
                    "-o", f"{run}/scratch/{case}.trace", *argv]
    env = common.tool_environment(run, manifest) | {
        REQUEST_ENV: common.request_id(run, case), "XIAO_RUNTIME_LIBRARY": runtime,
    }
    return argv, launched, env, paths


def sparse(path, prefix, size):
    require(len(prefix) < 4096 < size, "invalid sparse fixture dimensions")
    with path.open("xb") as stream:
        stream.write(prefix)
        stream.truncate(size)
        stream.flush()
        os.fsync(stream.fileno())
    path.chmod(0o444)


def sparse_state(path, prefix, size):
    state = common.file_state(path)
    require(state["bytes"] == size and state["mode"] == 0o444, "sparse fixture length or mode differs")
    with path.open("rb") as stream:
        require(stream.read(len(prefix)) == prefix, "sparse fixture prefix differs")
        fd = stream.fileno()
        start = os.lseek(fd, 0, os.SEEK_DATA)
        hole = os.lseek(fd, 0, os.SEEK_HOLE)
        try:
            os.lseek(fd, hole, os.SEEK_DATA)
        except OSError as error:
            require(error.errno == errno.ENXIO, "trailing hole could not be verified")
        else:
            raise ValueError("unexpected data after the first hole")
    allocated = path.stat().st_blocks * 512
    require(start == 0 and hole == allocated == 4096, "unexpected sparse extent")
    return state | {"path": str(path), "allocated_bytes": allocated, "prefix_sha256": sha(prefix),
                    "first_data": start, "first_hole": hole, "tail_is_hole": True}


def fixture_state(case, plan, run, prefix, over_prefix):
    if case in EXACT:
        script, runtime, leaf = (Path(item["path"]) for item in plan["graph"][:3])
        return [{"path": str(path), "allocated_bytes": path.stat().st_blocks * 512} | common.file_state(path)
                for path in (script, runtime)] + [sparse_state(leaf, prefix, plan["graph"][2]["bytes"])]
    if case == "fla-over":
        return [sparse_state(run / "cli/fla-over.o", over_prefix, prepare.LIMIT + 1)]
    return []


def read_publication(run, receipt, group, publication):
    output = (run / "cli/sub-iterator").read_bytes()
    identity = common.embedded(output)
    key = sha(identity)
    cache = run / "cli/.xiao-cache" / common.DOMAIN / key
    record = (cache / "success.json").read_bytes()
    require((cache / "artifact").read_bytes() == output and publication["identity_sha256"] == key,
            "published ELF, response and cached ELF differ")
    require(prepare.unique_json(record)["exe_sha256"] == sha(output), "success record ELF hash differs")
    for suffix, data in (("identity", identity), ("success", record)):
        path = receipt / f"{group}.{suffix}.json"
        if path.exists():
            require(path.read_bytes() == data + b"\n", "identity or success record changed on a hit")
        else:
            put(receipt, path.name, data + b"\n")
    return {"bytes": len(output), "sha256": sha(output), "identity_sha256": key,
            "gzip_base64_bytes": len(common.encoded(output))}


def run_case(run, case, receipt, manifest, plan, prefix, over_prefix, core):
    work, scratch = run / "cli", run / "scratch"
    argv, launched, env, filters = case_command(run, case, manifest, plan)
    fixtures = fixture_state(case, plan, run, prefix, over_prefix)
    before = common.snapshot(work, scratch)
    print(f"Running {case} through Bun", flush=True)
    exit_code, out, err, timing = common.measured_cli(launched, work, env, scratch, core["path"], bool(filters))
    for suffix, data in zip(STREAMS, (out, err)):
        put(receipt, f"{case}.{suffix}", data)
    response = prepare.unique_json(out)
    require(response["request_id"] == common.request_id(run, case) and response["exit_code"] == exit_code,
            f"{case}: CLI response is not bound to the actual exit and request")
    error = response.get("error", {})
    print(f"{case}: exit {exit_code} / {error.get('code')} / {error.get('phase')} "
          f"in {timing['elapsed_ns'] / 10**9:.3f} s", flush=True)
    trace = None
    if filters:
        data, trace = common.collect_trace(scratch, case)
        put(receipt, f"{case}.trace.gz.b64", data)
    after = common.snapshot(work, scratch)
    after_inputs = fixture_state(case, plan, run, prefix, over_prefix)
    require(fixtures == after_inputs, f"{case}: fixtures changed during the build")
    observed, cache_hit = None, None
    if not exit_code:
        publication = prepare.unique_json(response["value"]["value"])
        cache_hit = publication["cache_hit"]
        group = "exact" if case in EXACT else "baseline"
        observed = read_publication(run, receipt, group, publication)
    else:
        require(before == after, f"{case}: failed build changed the prior EXE or cache")
    result, execution = prepare.run_logged([f"{work}/sub-iterator"], work, prepare.command_env(run), 15)
    require((result.returncode, result.stdout, result.stderr) == (0, b"1\n", b""), f"{case}: prior/current ELF failed")
    for suffix, data in zip(STREAMS[2:], (result.stdout, result.stderr)):
        put(receipt, f"{case}.{suffix}", data)
    return {
        "case": case, "argv": argv, "launched_argv": launched, "cwd": str(work), "env": env,
        "request_id": response["request_id"], "exit": exit_code, "code": error.get("code"),
        "stage": error.get("phase"), "cache_hit": cache_hit, "traced": bool(filters), "trace": trace,
        "stdout": out.decode(), "stderr": err.decode(), **timing, "before": before, "after": after,
        "fixtures_before": fixtures, "fixtures_after": after_inputs, "publication": observed,
        "run": execution | {"stdout_hex": result.stdout.hex(), "stderr_hex": result.stderr.hex()},
    }


def collect(run, receipt):
    prepare.check_checkout()
    work, scratch = run / "cli", run / "scratch"
    require(not any(work.iterdir()) and not any((parent / "config.xiao").exists()
            for parent in (work, *work.parents)), "initial work directory or ambient configuration differs")
    prep, candidate = common.verify_build_on_disk(run)
    manifest = prepare.unique_json(candidate)
    put(receipt, "candidate-linux.json", candidate)
    put(receipt, "cargo.log", (scratch / "cargo.log").read_bytes())
    cli_archive = cli_snapshot(run)
    dependencies = cli_dependencies(run)
    source = prepare.repo_blob(prepare.SOURCE)
    require(source.endswith(b"\n") and b"\r" not in source, "Xiao source is not LF")
    source_file = work / "sub-iterator.xiao"
    source_file.write_bytes(source)
    fixed = common.materials(manifest)
    smoke = common.warmup(run, manifest)
    env = common.tool_environment(run, manifest)
    clang = next(row["path"] for row in manifest["files"] if row["role"] == "clang")
    (scratch / "padding.s").write_bytes(ASSEMBLY)
    argv = [clang, "-target", prepare.RUST_TARGET, "-c", "-x", "assembler", "padding.s", "-o", "padding.o"]
    result, prefix_build = prepare.run_logged(argv, scratch, env, common.WARMUP_TIMEOUT)
    require((result.returncode, result.stdout, result.stderr) == (0, b"", b""), "native padding compile failed")
    prefix = (scratch / "padding.o").read_bytes()
    over_prefix = Path(prepare.NATIVE_PREFIX).read_bytes()
    require(prepare.elf_x64(prefix) and prepare.elf_x64(over_prefix), "expected x86_64 ELF prefixes")
    for name, data in (("padding-prefix.o.b64", prefix), ("native-prefix.o.b64", over_prefix)):
        put(receipt, name, base64.b64encode(data) + b"\n")
    put(receipt, "fixture-script.ld", SCRIPT)
    plan = budget_plan(run, manifest, prep, fixed)
    require(plan["graph_bytes"] == prepare.LIMIT and plan["inventory_bytes"] < prepare.INVENTORY_LIMIT,
            "fixture does not fit the specified budgets")
    core = prep["build"]["core"]

    def run_cli(case):
        return run_case(run, case, receipt, manifest, plan, prefix, over_prefix, core)

    rows = [run_cli(case) for case in CASES[:2]]
    script, runtime, leaf = (Path(item["path"]) for item in plan["graph"][:3])
    script.write_bytes(SCRIPT)
    script.chmod(0o444)
    shutil.copyfile(prepare.RUNTIME, runtime)
    runtime.chmod(0o444)
    require(prepare.file_sha(runtime) == prepare.file_sha(prepare.RUNTIME), "Runtime copy differs from fixed Runtime")
    sparse(leaf, prefix, plan["graph"][2]["bytes"])
    rows.append(run_cli(EXACT[0]))
    if rows[-1]["exit"] == 0:
        rows.append(run_cli(EXACT[1]))
    for path in (script, runtime, leaf):
        path.unlink()
    sparse(work / "fla-over.o", over_prefix, prepare.LIMIT + 1)
    rows.append(run_cli("fla-over"))
    require(all(before["after"] == after["before"] for before, after in zip(rows, rows[1:])),
            "the CLI publication state chain differs")
    core_after = common.verify_core_on_disk(run, prep, candidate)
    require(common.materials(manifest) == fixed and common.root_inventory(run) == prep["private_root"]
            and cli_dependencies() == dependencies
            and all(package_tree(run / "cli-source/node_modules" / name) == {
                key: row[key] for key in ("bytes", "files", "sha256")
            } for name, row in dependencies.items())
            and source_file.read_bytes() == source, "fixed materials or source changed during the probe")
    return {
        "schema_version": SCHEMA, "batch": BATCH, "complete": True, "head": HEAD, "checkout_head": HEAD,
        "checkout_path": REPO.as_posix(), "branch": prepare.git("branch", "--show-current").decode().strip(),
        "platform": platform.platform(), "platform_family": "wsl-linux-x86_64",
        "kernel": platform.release(), "distribution": platform.freedesktop_os_release().get("PRETTY_NAME"),
        "python": platform.python_version(), "bun_path": prepare.BUN, "bun": smoke["bun"]["stdout"].strip(),
        "run_dir": str(run), "archive": prep["archive"], "cli_archive": cli_archive, "cli_dependencies": dependencies,
        "prepare": prep, "core_after": core_after, "fixed_materials": fixed, "warmup": smoke, "warmup_env": env,
        "padding_compile": prefix_build | {"stdout": result.stdout.decode(), "stderr": result.stderr.decode(),
                                             "assembly": ASSEMBLY.decode()},
        "fixture_source": {"path": prepare.NATIVE_PREFIX, "sha256": sha(over_prefix), "bytes": len(over_prefix)},
        "source_path": prepare.SOURCE, "source_sha256": sha(source),
        "source_blobs": {path: sha(prepare.repo_blob(path)) for path in SOURCE_FILES},
        "limits": common.LIMITS, "budget_policy": common.BUDGET_POLICY, "measurement": common.MEASUREMENT,
        "budget_plan": plan, "records": rows, "not_run": NOT_RUN,
    }


def main():
    require(__debug__, "probe requires Python without optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", type=Path, required=True)
    parser.add_argument("--receipt", type=Path, required=True)
    args = parser.parse_args()
    common.capture = collect
    common.run_probe(args.run_dir, args.receipt)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"probe: {error}")
