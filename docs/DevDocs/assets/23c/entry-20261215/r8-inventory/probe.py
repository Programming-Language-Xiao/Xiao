"""Actual Bun CLI probe for 23C-R8 inventory entry/depth/byte quotas (WSL Linux).

Builds one candidate xiao-core from an isolated Git archive of HEAD whose copied
linux.json prepends a temporary fixture root to link_directories. The fixed
manifest, tools, materials, runtime archive and source remain untouched.
"""

import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tarfile
import tempfile
import time

EXPECTED_HEAD = "75a65a71c3036551084cb21d97235655bc19ec03"
MANIFEST_REL = Path("core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json")
SOURCE_REL = Path("docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao")
RUNTIME = Path("/root/23c2b-fixture-linux/libxiao_runtime.a")
CARGO_TARGET = Path("/root/23c6-build/target")
BUN_DIR = Path("/root/23b2-tools/bun-linux-x64")
MAX_SEARCH_ROOTS = 64
MAX_ENTRIES = 20_000
MAX_DEPTH = 16
MAX_BYTES = 2 * 1024 * 1024 * 1024
MAX_INPUT_NODES = 4_096
MAX_INPUT_BYTES = 512 * 1024 * 1024
MAX_SCRIPT_TOKENS = 16_384
MAX_SCRIPT_REFERENCES = 4_096
TEXT_BYTES = 1024 * 1024
RSS_INTERVAL_SECONDS = 0.025
BUILD_BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"
EVIDENCE_LIMIT = 1024 * 1024


def sha(path):
    with Path(path).open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def write_json(path, value):
    Path(path).write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


def cache_snapshot(work):
    cache = Path(work) / ".xiao-cache" / "xiao.obfuscation.v1"
    if not cache.exists():
        return {}
    return {
        str(path.relative_to(cache)): sha(path)
        for path in cache.rglob("*")
        if path.is_file()
    }


def embedded(path):
    data = Path(path).read_bytes()
    magic = b"XIAO-OBF-V1\0"
    assert data.count(magic) == 1, "embedded identity marker count"
    at = data.index(magic) + len(magic)
    length = int.from_bytes(data[at : at + 8], "little")
    payload = data[at + 8 : at + 8 + length]
    assert data[at + 8 + length : at + 8 + length + 64] == hashlib.sha256(payload).hexdigest().encode()
    value = json.loads(payload)
    assert value["domain"] == "xiao.obfuscation.v1"
    return value


class LinuxRssSampler:
    """Sample the summed resident set of a process tree through /proc."""

    def sample(self, root_pid):
        parents = {}
        try:
            entries = os.listdir("/proc")
        except OSError:
            return 0
        for entry in entries:
            if not entry.isdigit():
                continue
            try:
                data = Path(f"/proc/{entry}/stat").read_bytes()
                fields = data[data.rfind(b")") + 2 :].split()
                parents[int(entry)] = int(fields[1])
            except (OSError, IndexError, ValueError):
                continue
        pids = {root_pid}
        changed = True
        while changed:
            changed = False
            for pid, parent in parents.items():
                if parent in pids and pid not in pids:
                    pids.add(pid)
                    changed = True
        total = 0
        for pid in pids:
            try:
                text = Path(f"/proc/{pid}/status").read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
            for line in text.splitlines():
                if line.startswith("VmRSS:"):
                    try:
                        total += int(line.split()[1]) * 1024
                    except (IndexError, ValueError):
                        pass
                    break
        return total


def run_sampled(argv, env, cwd, timeout, stdout_path, stderr_path, sampler):
    started = time.monotonic()
    peak_bytes = 0
    samples = 0
    with stdout_path.open("wb") as stdout, stderr_path.open("wb") as stderr:
        process = subprocess.Popen(
            argv,
            env=env,
            cwd=cwd,
            stdout=stdout,
            stderr=stderr,
            start_new_session=True,
        )
        try:
            while process.poll() is None:
                try:
                    rss = sampler.sample(process.pid)
                except Exception:
                    rss = 0
                if rss:
                    peak_bytes = max(peak_bytes, rss)
                    samples += 1
                if time.monotonic() - started > timeout:
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    process.wait(timeout=30)
                    raise TimeoutError(f"command timed out after {timeout}s: {argv}")
                time.sleep(RSS_INTERVAL_SECONDS)
            exit_code = process.wait()
        finally:
            if process.poll() is None:
                try:
                    os.killpg(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                process.wait(timeout=30)
    elapsed = time.monotonic() - started
    return exit_code, elapsed, peak_bytes, samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=None)
    args = parser.parse_args()
    script_dir = Path(__file__).resolve().parent
    repo = script_dir.parents[5]
    receipt = (args.receipt or script_dir).resolve()
    receipt.mkdir(parents=True, exist_ok=True)
    sys.dont_write_bytecode = True

    subprocess.run(
        ["git", "-C", str(repo), "diff", "--quiet", EXPECTED_HEAD, "--",
         ".cargo/config.toml", "core/rust", "stdlib", "cli/ts", "package.json", "bun.lock",
         "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"],
        check=True, timeout=180,
    )
    head = EXPECTED_HEAD

    fixed_manifest_path = repo / MANIFEST_REL
    fixed_manifest_sha = sha(fixed_manifest_path)
    manifest = json.loads(fixed_manifest_path.read_text(encoding="utf-8"))
    tools = {item["role"]: item["path"] for item in manifest["files"]}
    for role in ("opt", "clang", "llvm-as", "llc", "plugin", "linker"):
        assert role in tools, role

    materials_before = {}
    for item in manifest["files"]:
        path = Path(item["path"])
        assert path.is_file(), path
        digest = sha(path)
        assert digest == item["sha256"], (item["role"], path)
        materials_before[str(path)] = digest

    runtime = RUNTIME.resolve()
    source_path = (repo / SOURCE_REL).resolve()
    assert runtime.is_file(), runtime
    assert source_path.is_file(), source_path
    runtime_sha = sha(runtime)
    source_sha = sha(source_path)
    plugin_sha = sha(Path(tools["plugin"]))

    rows = []
    summary = {
        "schema_version": 1,
        "batch": "23C-R8-INVENTORY",
        "platform": "WSL Linux x86_64",
        "head": head,
        "complete": False,
        "fixed_manifest_sha256": fixed_manifest_sha,
        "plugin_sha256": plugin_sha,
        "runtime_path": str(runtime),
        "runtime_sha256": runtime_sha,
        "source_path": str(source_path),
        "source_sha256": source_sha,
        "materials_sha256": materials_before,
        "budget_policy": BUILD_BUDGET_POLICY,
        "limits": {
            "inventory_search_roots": MAX_SEARCH_ROOTS,
            "inventory_entries": MAX_ENTRIES,
            "inventory_depth_root_zero": MAX_DEPTH,
            "inventory_bytes": MAX_BYTES,
            "link_input_nodes": MAX_INPUT_NODES,
            "link_input_bytes": MAX_INPUT_BYTES,
            "script_tokens": MAX_SCRIPT_TOKENS,
            "script_references": MAX_SCRIPT_REFERENCES,
            "text_bytes": TEXT_BYTES,
            "build_budget_policy": BUILD_BUDGET_POLICY,
        },
        "rss_sampling": {
            "method": "sum of process-tree resident set from /proc/<pid>/status VmRSS",
            "interval_ms": int(RSS_INTERVAL_SECONDS * 1000),
            "lower_bound": True,
            "note": (
                "interval_ms is the sleep after each scan, not the effective sample period; "
                "polled tree VmRSS is a lower bound on peak memory: spikes between samples, "
                "short-lived helper processes, non-resident pages and kernel/page-cache memory "
                "are not included."
            ),
        },
        "inventory": {
            "roots": None,
            "files_per_root": [],
            "fixed_files_per_root": [],
        },
        "records": rows,
    }

    def save():
        write_json(receipt / "summary.json", summary)

    save()
    work_root = Path(
        tempfile.mkdtemp(prefix="xiao-r8-inventory-", dir="/root")
    ).resolve()
    summary["work_root"] = str(work_root)
    assert not any((path / "config.xiao").exists() for path in (work_root, *work_root.parents))
    fixture = work_root / "fixture-root"
    candidate_core = work_root / "candidate-core"
    cleanup = {
        "work_root": str(work_root),
        "fixture_root": str(fixture),
        "candidate_core": str(candidate_core),
        "removed": False,
        "fixture_root_removed": False,
        "candidate_core_removed": False,
        "leftover_temp_directories": [],
        "shared_cargo_target_dir": str(CARGO_TARGET),
        "note": (
            "work tree contains the git snapshot, fixture root, candidate core copy, CLI work "
            "directory and cache; all are removed at exit. The existing shared Cargo target "
            "cache is reused for the isolated snapshot build and is not inside the repository."
        ),
    }
    try:
        fixture.mkdir()
        snapshot = work_root / "xiao"
        snapshot.mkdir()
        archive = work_root / "xiao.tar"
        archive_run = subprocess.run(
            [
                "git",
                "-C",
                str(repo),
                "-c", "core.autocrlf=false", "-c", "core.eol=lf",
                "archive",
                "--format=tar",
                f"--output={archive}",
                head,
                "--",
                ".cargo/config.toml",
                "core/rust",
                "stdlib",
            ],
            capture_output=True,
            text=True,
            timeout=180,
        )
        assert archive_run.returncode == 0, archive_run.stderr
        archive_sha = sha(archive)
        with tarfile.open(archive) as tar:
            tar.extractall(snapshot, filter="data")
        archive.unlink()
        crlf_archive_run = subprocess.run(
            ["git", "-C", str(repo), "-c", "core.autocrlf=true", "archive", "--format=tar", head,
             "--", ".cargo/config.toml", "core/rust", "stdlib"],
            capture_output=True, timeout=180,
        )
        assert crlf_archive_run.returncode == 0, crlf_archive_run.stderr
        crlf_archive_sha = hashlib.sha256(crlf_archive_run.stdout).hexdigest()
        summary["snapshot"] = {
            "head": head,
            "scope": "git archive HEAD -- .cargo/config.toml core/rust stdlib",
            "archive_sha256": archive_sha,
            "archive_sha256_canonical_lf": archive_sha,
            "archive_sha256_original_crlf": crlf_archive_sha,
            "archive_sha256_note": "archive_sha256/canonical_lf are canonical LF digests; original_crlf is the same commit under core.autocrlf=true",
        }

        snap_manifest = snapshot / MANIFEST_REL
        assert json.loads(snap_manifest.read_text(encoding="utf-8")) == manifest
        candidate = copy.deepcopy(manifest)
        original_dirs = list(manifest["link_directories"])
        candidate["link_directories"] = [str(fixture), *original_dirs]
        changed = [
            key
            for key in sorted(set(manifest) | set(candidate))
            if manifest.get(key) != candidate.get(key)
        ]
        assert changed == ["link_directories"], changed
        candidate_text = json.dumps(candidate, indent=2) + "\n"
        snap_manifest.write_text(candidate_text, encoding="utf-8")
        candidate_copy = receipt / "candidate-linux.json"
        candidate_copy.write_bytes(candidate_text.encode("utf-8"))
        candidate_manifest_sha = sha(candidate_copy)
        summary["candidate_manifest"] = "candidate-linux.json"
        summary["candidate_manifest_sha256"] = candidate_manifest_sha
        summary["manifest_diff"] = {
            "only_field": "link_directories",
            "original": original_dirs,
            "candidate": candidate["link_directories"],
            "prepended_fixture_root": str(fixture),
            "note": (
                "The isolated manifest prepends one temporary fixture root before the fixed "
                "SDK/CRT roots. Other manifest fields and all manifest file digests are fixed; "
                "the fixed SDK roots remain so the candidate core can still link and populate "
                "a success cache for protection checks."
            ),
        }
        summary["inventory"]["roots"] = candidate["link_directories"]
        save()

        build_env = dict(
            os.environ,
            CARGO_BUILD_JOBS="2",
            CARGO_PROFILE_DEV_OPT_LEVEL="1",
            CARGO_TARGET_DIR=str(CARGO_TARGET),
            PATH=f"/root/.cargo/bin:{BUN_DIR}:{os.environ.get('PATH', '')}",
        )
        build_argv = [
            "cargo",
            "build",
            "--locked",
            "--offline",
            "--manifest-path",
            str(snapshot / "core/rust/Cargo.toml"),
            "-p",
            "xiao-driver",
            "--bin",
            "xiao-core",
            "-j",
            "2",
        ]
        build_started = time.monotonic()
        build = subprocess.run(
            build_argv,
            env=build_env,
            cwd=snapshot,
            capture_output=True,
            timeout=1200,
        )
        build_elapsed = round(time.monotonic() - build_started, 3)
        build_log = (
            f"HEAD {head}\n"
            f"command: {' '.join(build_argv)}\n"
            f"target_dir: {CARGO_TARGET}\n"
            f"exit {build.returncode}\n"
            f"elapsed_seconds {build_elapsed}\n\n"
        ).encode() + build.stdout + b"\n--- stderr ---\n" + build.stderr
        (receipt / "wsl-core-build.log").write_bytes(build_log)
        assert build.returncode == 0, build_log.decode("utf-8", "replace")[-4000:]
        core_src = CARGO_TARGET / "debug" / "xiao-core"
        assert core_src.is_file(), core_src
        shutil.copyfile(core_src, candidate_core)
        candidate_core.chmod(0o755)
        core_sha = sha(candidate_core)
        with (receipt / "wsl-core-build.log").open("ab") as handle:
            handle.write(f"\ncore_sha256 {core_sha}\n".encode())
        summary["core_build"] = {
            "argv": build_argv,
            "exit": build.returncode,
            "elapsed_seconds": build_elapsed,
            "target_dir": str(CARGO_TARGET),
            "log": "wsl-core-build.log",
        }
        summary["core_sha256"] = core_sha
        save()

        bun = shutil.which("bun", path=f"{BUN_DIR}{os.pathsep}{os.environ.get('PATH', '')}")
        assert bun, "bun not found"
        cli_work = work_root / "cli"
        cli_work.mkdir()
        assert not any((path / "config.xiao").exists() for path in (cli_work, *cli_work.parents))
        source = cli_work / "sub-iterator.xiao"
        shutil.copyfile(source_path, source)
        output = cli_work / "sub-iterator"
        cli_env = dict(
            os.environ,
            XIAO_HOME=str(cli_work / "home"),
            NO_COLOR="1",
            PATH=(
                f"{BUN_DIR}:/root/.cargo/bin:{Path(tools['opt']).parent}:"
                f"{os.environ.get('PATH', '')}"
            ),
        )
        for role, key in (
            ("clang", "XIAO_CLANG"),
            ("llvm-as", "XIAO_LLVM_AS"),
            ("llc", "XIAO_LLC"),
            ("opt", "XIAO_OPT"),
        ):
            cli_env[key] = tools[role]
        sampler = LinuxRssSampler()

        def build_case(case, target):
            argv = [
                bun,
                str(repo / "cli/ts/src/main.ts"),
                "build",
                str(source),
                "-o",
                str(target),
                "-O0",
                "-sub",
                "--obf-seed",
                "1",
                "--json",
            ]
            overrides = {
                "XIAO_CORE_PATH": str(candidate_core.resolve()),
                "XIAO_RUNTIME_LIBRARY": str(runtime),
            }
            exit_code, elapsed, peak_bytes, samples = run_sampled(
                argv,
                {**cli_env, **overrides},
                cli_work,
                380,
                receipt / f"{case}.stdout.log",
                receipt / f"{case}.stderr.log",
                sampler,
            )
            row = {
                "case": case,
                "argv": argv,
                "overrides": overrides,
                "exit": exit_code,
                "elapsed_seconds": round(elapsed, 3),
                "rss_sampled_peak_bytes": peak_bytes,
                "rss_sampled_peak_kib": round(peak_bytes / 1024, 1),
                "rss_samples": samples,
            }
            rows.append(row)
            save()
            response = json.loads(
                (receipt / f"{case}.stdout.log").read_text(encoding="utf-8")
            )
            error = response.get("error") or {}
            row.update(
                code=error.get("code", response.get("code")),
                stage=error.get("phase"),
            )
            save()
            return row, response

        def run_binary(case, target):
            result = subprocess.run(
                [str(target)], cwd=cli_work, capture_output=True, timeout=15
            )
            (receipt / f"{case}.run.stdout.log").write_bytes(result.stdout)
            (receipt / f"{case}.run.stderr.log").write_bytes(result.stderr)
            return {
                "exit": result.returncode,
                "stdout_hex": result.stdout.hex(),
                "stderr_hex": result.stderr.hex(),
            }

        row, response = build_case("baseline-miss", output)
        assert row["exit"] == 0, row
        published = json.loads(response["value"]["value"])
        identity = embedded(output)
        write_json(receipt / "baseline-miss.identity.json", identity)
        row.update(
            cache_hit=published["cache_hit"],
            identity_sha256=published["identity_sha256"],
            exe_sha256=sha(output),
            run=run_binary("baseline-miss", output),
            status="success",
        )
        save()
        assert published["published"] is True and row["cache_hit"] is False, row
        assert row["run"] == {"exit": 0, "stdout_hex": "310a", "stderr_hex": ""}, row
        assert identity["core_sha256"] == core_sha
        assert identity["budget_policy"] == BUILD_BUDGET_POLICY
        assert identity["config"] == {"passes": ["sub"], "schema_version": 1, "seed": "1"}
        assert identity["optimization"] == 0
        assert identity["source_sha256"] == source_sha
        assert any(
            item["role"] == "plugin" and item["sha256"] == plugin_sha
            for item in identity["tools"]["files"]
        )
        roots_identity = identity["runtime_link_inputs"]["sdk_crt_search_inputs"]
        assert len(roots_identity) == 3, len(roots_identity)
        assert roots_identity[0]["files"] == [], "fixture root must be empty for baseline"
        counts = [len(root["files"]) for root in roots_identity]
        summary["inventory"]["files_per_root"] = counts
        summary["inventory"]["fixed_files_per_root"] = counts[1:]
        assert all(count > 0 for count in counts[1:]), counts
        baseline_exe_sha = row["exe_sha256"]
        baseline_run = row["run"]
        cache_after_miss = cache_snapshot(cli_work)
        assert cache_after_miss, "expected success cache after baseline miss"
        summary["baseline_cache_files"] = cache_after_miss
        save()

        row, response = build_case("baseline-hit", output)
        assert row["exit"] == 0, row
        published = json.loads(response["value"]["value"])
        identity_hit = embedded(output)
        write_json(receipt / "baseline-hit.identity.json", identity_hit)
        row.update(
            cache_hit=published["cache_hit"],
            identity_sha256=published["identity_sha256"],
            exe_sha256=sha(output),
            run=run_binary("baseline-hit", output),
            status="success",
        )
        save()
        assert published["published"] is True and row["cache_hit"] is True, row
        assert row["identity_sha256"] == rows[0]["identity_sha256"]
        assert row["exe_sha256"] == baseline_exe_sha
        assert row["run"] == baseline_run
        assert identity_hit == identity
        assert cache_snapshot(cli_work) == cache_after_miss
        row.update(identity_matches_baseline=True, cache_unchanged=True)
        save()

        def clear_fixture():
            for child in list(fixture.iterdir()):
                if child.is_dir() and not child.is_symlink():
                    shutil.rmtree(child)
                else:
                    child.unlink()

        def rejected(case, expected_stage, fixture_meta):
            previous_sha = sha(output)
            cached = cache_snapshot(cli_work)
            assert cached and cached == cache_after_miss, (case, "cache baseline")
            assert previous_sha == baseline_exe_sha, case
            row, _ = build_case(case, output)
            after_sha = sha(output)
            cache_after = cache_snapshot(cli_work)
            ir_files = sorted(
                str(path.relative_to(cli_work))
                for path in list(cli_work.rglob("*.ll")) + list(cli_work.rglob("*.bc"))
            )
            staging = sorted(
                str(path.relative_to(work_root))
                for path in list(cli_work.glob(".xiao-obf-*"))
                + list(work_root.glob(".xiao-obf-*"))
            )
            run_after = run_binary(case, output)
            row.update(
                fixture=dict(fixture_meta, expected_stage=expected_stage),
                old_exe_sha256_before=previous_sha,
                old_exe_sha256_after=after_sha,
                no_ir=not ir_files,
                no_new_ir_or_bc=not ir_files,
                cache_unchanged=cache_after == cached,
                staging_clean=not staging,
                old_exe_run=run_after,
            )
            save()
            assert (
                row["exit"],
                row["code"],
                row["stage"],
            ) == (2, "X11-CLI-OBF-007", expected_stage), row
            assert after_sha == previous_sha, row
            assert cache_after == cached, row
            assert not ir_files and not staging, (ir_files, staging)
            assert run_after == baseline_run, row
            row["status"] = "rejected"
            save()

        clear_fixture()
        entry_count = MAX_ENTRIES + 1
        for index in range(entry_count):
            handle = os.open(fixture / f"e{index:05d}", os.O_CREAT | os.O_WRONLY, 0o600)
            os.close(handle)
        actual_entries = sum(1 for _ in fixture.iterdir())
        assert actual_entries == entry_count, actual_entries
        rejected(
            "inventory-entries",
            "identity-resource-budget",
            {
                "kind": "flat-empty-entries",
                "entries": actual_entries,
                "directories": 0,
                "root_depth": 0,
                "max_entries": MAX_ENTRIES,
                "trigger": "entry counter exceeds 20,000 while enumerating fixture root",
            },
        )
        clear_fixture()

        deep = fixture
        for level in range(1, MAX_DEPTH + 2):
            deep = deep / f"d{level:02d}"
            deep.mkdir()
        relative_deep = deep.relative_to(fixture)
        assert len(relative_deep.parts) == MAX_DEPTH + 1 == 17
        rejected(
            "inventory-depth",
            "identity-directory-depth",
            {
                "kind": "nested-directories",
                "nested_directories": len(relative_deep.parts),
                "root_depth": 0,
                "deepest_depth": len(relative_deep.parts),
                "max_depth": MAX_DEPTH,
                "deepest_relative": str(relative_deep),
                "trigger": "directory depth 17 exceeds 16 at directory entry",
            },
        )
        clear_fixture()

        sparse = fixture / "sparse-2gib.bin"
        sparse_size = MAX_BYTES + 1
        handle = os.open(sparse, os.O_CREAT | os.O_WRONLY, 0o600)
        try:
            os.ftruncate(handle, sparse_size)
        finally:
            os.close(handle)
        sparse_stat = os.stat(sparse)
        allocated_bytes = sparse_stat.st_blocks * 512
        assert sparse_stat.st_size == sparse_size, sparse_stat.st_size
        assert allocated_bytes < 1024 * 1024, allocated_bytes
        rejected(
            "inventory-bytes",
            "identity-resource-budget",
            {
                "kind": "sparse-file",
                "file_name": sparse.name,
                "file_bytes": sparse_stat.st_size,
                "allocated_bytes": allocated_bytes,
                "max_bytes": MAX_BYTES,
                "root_depth": 0,
                "trigger": "metadata length exceeds remaining 2 GiB before open/read",
            },
        )
        sparse.unlink()
        assert not sparse.exists()

        for item in manifest["files"]:
            path = Path(item["path"])
            assert sha(path) == item["sha256"], path
        assert sha(fixed_manifest_path) == fixed_manifest_sha
        assert sha(runtime) == runtime_sha
        assert sha(source_path) == source_sha
        assert sha(candidate_copy) == candidate_manifest_sha
        summary["fixed_materials_unchanged"] = True
        summary["complete"] = True
        save()
    finally:
        shutil.rmtree(work_root, ignore_errors=True)
        leftovers = sorted(
            path.name
            for path in Path("/root").iterdir()
            if path.name.startswith("xiao-r8-inventory-")
        )
        cleanup.update(
            removed=not work_root.exists(),
            fixture_root_removed=not fixture.exists(),
            candidate_core_removed=not candidate_core.exists(),
            leftover_temp_directories=leftovers,
        )
        summary["cleanup"] = cleanup
        write_json(receipt / "cleanup.json", cleanup)
        save()
        assert cleanup["removed"] and not leftovers, cleanup

    for path in receipt.rglob("*"):
        if path.is_file():
            assert path.stat().st_size < EVIDENCE_LIMIT, (path, path.stat().st_size)
    assert not list(receipt.rglob("__pycache__")), "unexpected __pycache__ in receipt"


if __name__ == "__main__":
    main()
