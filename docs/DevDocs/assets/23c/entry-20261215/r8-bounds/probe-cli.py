"""Run fixed-tool CLI builds and reject synthetic link inputs in a temporary directory."""

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


def cache_snapshot(work):
    cache = work / ".xiao-cache" / "xiao.obfuscation.v1"
    return {str(path.relative_to(cache)): path_sha(path) for path in cache.rglob("*") if path.is_file()}


def path_sha(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("core", "baseline-core", "runtime", "manifest", "receipt"):
        parser.add_argument("--" + flag, type=Path, required=True)
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[6]
    receipt = args.receipt.resolve()
    receipt.mkdir(parents=True)

    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location(
        "identity_reader", repo / "docs/DevDocs/assets/23b/entry-20261213/probe-cli.py"
    )
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    source_path = repo / "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
    manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
    tools = {item["role"]: item["path"] for item in manifest["files"]}
    bun = shutil.which("bun")
    assert bun, "Bun not found"
    rows = []
    summary = dict(
        complete=False,
        records=rows,
        core_sha256=path_sha(args.core),
        baseline_core_sha256=path_sha(args.baseline_core),
        runtime_sha256=path_sha(args.runtime),
        manifest_sha256=path_sha(args.manifest),
        plugin_sha256=path_sha(Path(tools["plugin"])),
        source_sha256=path_sha(source_path),
    )

    def save():
        write_json(receipt / "summary.json", summary)

    save()
    with tempfile.TemporaryDirectory(prefix="xiao-r8-bounds-") as temp:
        work = Path(temp).resolve()
        assert not any((path / "config.xiao").exists() for path in (work, *work.parents))
        env = dict(os.environ, XIAO_HOME=str(work / "home"), NO_COLOR="1")
        for role, key in (("clang", "XIAO_CLANG"), ("llvm-as", "XIAO_LLVM_AS"),
                          ("llc", "XIAO_LLC"), ("opt", "XIAO_OPT")):
            env[key] = tools[role]
        source = work / "sub-iterator.xiao"
        shutil.copyfile(source_path, source)
        suffix = ".exe" if os.name == "nt" else ""

        def build(case, core, runtime, output):
            argv = [bun, str(repo / "cli/ts/src/main.ts"), "build", str(source), "-o", str(output),
                    "-O0", "-sub", "--obf-seed", "1", "--json"]
            overrides = dict(XIAO_CORE_PATH=str(core.resolve()), XIAO_RUNTIME_LIBRARY=str(runtime))
            started = time.monotonic()
            result = subprocess.run(argv, env=env | overrides, cwd=work, capture_output=True, timeout=380)
            (receipt / f"{case}.stdout.log").write_bytes(result.stdout)
            (receipt / f"{case}.stderr.log").write_bytes(result.stderr)
            row = dict(case=case, argv=argv, overrides=overrides, exit=result.returncode,
                       elapsed_seconds=time.monotonic() - started)
            rows.append(row)
            save()
            response = json.loads(result.stdout)
            error = response.get("error") or {}
            row.update(code=error.get("code", response.get("code")), stage=error.get("phase"))
            save()
            return row, response

        def run(case, output):
            result = subprocess.run([str(output)], cwd=work, capture_output=True, timeout=15)
            (receipt / f"{case}.run.stdout.log").write_bytes(result.stdout)
            (receipt / f"{case}.run.stderr.log").write_bytes(result.stderr)
            return dict(exit=result.returncode, stdout_hex=result.stdout.hex(), stderr_hex=result.stderr.hex())

        output = work / f"candidate{suffix}"
        for case, core, binary, hit in (
            ("baseline", args.baseline_core, work / f"baseline{suffix}", False),
            ("candidate", args.core, output, False),
            ("repeat", args.core, output, True),
        ):
            row, response = build(case, core, args.runtime.resolve(), binary)
            assert row["exit"] == 0, row
            published = json.loads(response["value"]["value"])
            identity = helper.embedded(binary)
            write_json(receipt / f"{case}.identity.json", identity)
            row.update(cache_hit=published["cache_hit"], identity_sha256=published["identity_sha256"],
                       exe_sha256=path_sha(binary), run=run(case, binary))
            save()
            assert published["published"] and row["cache_hit"] is hit, row
            assert row["run"] == dict(exit=0, stdout_hex="310a", stderr_hex=""), row
            assert identity["core_sha256"] == path_sha(core)
            assert identity["budget_policy"] == "23c-128x-64MiB-300s-1GiB-v1"
            if case == "baseline":
                before = identity["runtime_link_inputs"]
            else:
                assert identity["runtime_link_inputs"] == before, "link-input identity changed"
            row["status"] = "success"
            save()

        assert rows[1]["identity_sha256"] == rows[2]["identity_sha256"]
        assert rows[1]["exe_sha256"] == rows[2]["exe_sha256"]
        summary["runtime_link_inputs_match_baseline"] = True
        summary["inventory_files_per_root"] = [len(root["files"]) for root in before["sdk_crt_search_inputs"]]

        def rejected(case, runtime, code, stage):
            previous_sha = path_sha(output)
            cached = cache_snapshot(work)
            assert cached, "expected populated success cache before rejection"
            row, _ = build(case, args.core, runtime, output)
            row.update(old_exe_sha256_before=previous_sha, old_exe_sha256_after=path_sha(output),
                       no_ir=not list(work.rglob("*.ll")) and not list(work.rglob("*.bc")),
                       cache_unchanged=cache_snapshot(work) == cached,
                       staging_clean=not list(work.glob(".xiao-obf-*")), old_exe_run=run(case, output))
            save()
            assert (row["exit"], row["code"], row["stage"]) == (2, code, stage), row
            assert row["old_exe_sha256_after"] == previous_sha, row
            assert row["no_ir"] and row["cache_unchanged"] and row["staging_clean"], row
            assert row["old_exe_run"] == rows[2]["run"], row
            row["status"] = "rejected"
            save()

        libname = "xiao_runtime.lib" if os.name == "nt" else "libxiao_runtime.a"
        fixture = work / "synthetic"
        fixture.mkdir()
        runtime = fixture / libname
        runtime.write_bytes(b" " * (1024 * 1024 + 1))
        summary["oversize_fixture_bytes"] = runtime.stat().st_size
        rejected("text-size", runtime, "X11-CLI-OBF-007", "link-text-size")
        runtime.unlink()

        # The absolute override names a file in synthetic/, with an alias pointing elsewhere.
        external = work / "external"
        external.mkdir()
        target = external / libname
        target.write_bytes(b"!<arch>\n")
        try:
            runtime.symlink_to(target)
        except OSError as error:
            if os.name != "nt" or error.winerror not in (5, 1314):
                raise
            rows.append(dict(case="symlink-escape", status="not_run", error=str(error)))
            save()
        else:
            rejected("symlink-escape", runtime, "X11-CLI-OBF-003", "link-input-outside-manifest-roots")

    summary.update(complete=True, temporary_directory_removed=not work.exists())
    save()


if __name__ == "__main__":
    main()
