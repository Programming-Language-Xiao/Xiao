"""Actual Bun CLI probe for 23C-R8 link-input resource quotas, inside a temporary directory."""

import argparse
import ctypes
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

MAX_INPUT_BYTES = 512 * 1024 * 1024
MAX_INPUT_NODES = 4096
MAX_SCRIPT_TOKENS = 16384
MAX_SCRIPT_REFERENCES = 4096
LOOKUP_PROBES = 65536
TEXT_BYTES = 1024 * 1024
RSS_INTERVAL_SECONDS = 0.025  # sleep after each scan; effective sample period is longer (Windows ~55-58 ms, WSL ~26.6 ms)
INVENTORY_SEARCH_ROOTS = 64
INVENTORY_ENTRIES = 20000
INVENTORY_DEPTH = 16
INVENTORY_BYTES = 2 * 1024 * 1024 * 1024
BUILD_BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


def path_sha(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def cache_snapshot(work):
    cache = work / ".xiao-cache" / "xiao.obfuscation.v1"
    return {str(path.relative_to(cache)): path_sha(path) for path in cache.rglob("*") if path.is_file()}


class WindowsRssSampler:
    """Sample the working set of a process tree through Toolhelp and psapi."""

    def __init__(self):
        import ctypes.wintypes as wintypes

        self.ctypes = ctypes
        self.wintypes = wintypes
        kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
        psapi = ctypes.WinDLL("psapi", use_last_error=True)
        self.kernel32 = kernel32

        class PROCESSENTRY32W(ctypes.Structure):
            _fields_ = [
                ("dwSize", wintypes.DWORD),
                ("cntUsage", wintypes.DWORD),
                ("th32ProcessID", wintypes.DWORD),
                ("th32DefaultHeapID", ctypes.c_size_t),
                ("th32ModuleID", wintypes.DWORD),
                ("cntThreads", wintypes.DWORD),
                ("th32ParentProcessID", wintypes.DWORD),
                ("pcPriClassBase", ctypes.c_long),
                ("dwFlags", wintypes.DWORD),
                ("szExeFile", wintypes.WCHAR * 260),
            ]

        class PROCESS_MEMORY_COUNTERS(ctypes.Structure):
            _fields_ = [
                ("cb", wintypes.DWORD),
                ("PageFaultCount", wintypes.DWORD),
                ("PeakWorkingSetSize", ctypes.c_size_t),
                ("WorkingSetSize", ctypes.c_size_t),
                ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
                ("QuotaPagedPoolUsage", ctypes.c_size_t),
                ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
                ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
                ("PagefileUsage", ctypes.c_size_t),
                ("PeakPagefileUsage", ctypes.c_size_t),
            ]

        self.PROCESSENTRY32W = PROCESSENTRY32W
        self.PROCESS_MEMORY_COUNTERS = PROCESS_MEMORY_COUNTERS
        self.invalid_handle = ctypes.c_void_p(-1).value
        kernel32.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
        kernel32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
        kernel32.Process32FirstW.argtypes = [wintypes.HANDLE, ctypes.POINTER(PROCESSENTRY32W)]
        kernel32.Process32FirstW.restype = wintypes.BOOL
        kernel32.Process32NextW.argtypes = [wintypes.HANDLE, ctypes.POINTER(PROCESSENTRY32W)]
        kernel32.Process32NextW.restype = wintypes.BOOL
        kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel32.OpenProcess.restype = wintypes.HANDLE
        kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
        kernel32.CloseHandle.restype = wintypes.BOOL
        psapi.GetProcessMemoryInfo.argtypes = [
            wintypes.HANDLE,
            ctypes.POINTER(PROCESS_MEMORY_COUNTERS),
            wintypes.DWORD,
        ]
        psapi.GetProcessMemoryInfo.restype = wintypes.BOOL
        self.get_memory = psapi.GetProcessMemoryInfo

    def _parents(self):
        snapshot = self.kernel32.CreateToolhelp32Snapshot(0x2, 0)
        if not snapshot or snapshot == self.invalid_handle:
            return {}
        parents = {}
        try:
            entry = self.PROCESSENTRY32W()
            entry.dwSize = self.ctypes.sizeof(self.PROCESSENTRY32W)
            ok = self.kernel32.Process32FirstW(snapshot, self.ctypes.byref(entry))
            while ok:
                parents[int(entry.th32ProcessID)] = int(entry.th32ParentProcessID)
                ok = self.kernel32.Process32NextW(snapshot, self.ctypes.byref(entry))
        finally:
            self.kernel32.CloseHandle(snapshot)
        return parents

    def sample(self, root_pid):
        parents = self._parents()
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
            handle = self.kernel32.OpenProcess(0x0410, False, pid)
            if not handle:
                handle = self.kernel32.OpenProcess(0x1010, False, pid)
            if not handle:
                continue
            try:
                counters = self.PROCESS_MEMORY_COUNTERS()
                counters.cb = self.ctypes.sizeof(self.PROCESS_MEMORY_COUNTERS)
                if self.get_memory(handle, self.ctypes.byref(counters), counters.cb):
                    total += int(counters.WorkingSetSize)
            finally:
                self.kernel32.CloseHandle(handle)
        return total


class LinuxRssSampler:
    """Sample the resident set of a process tree through /proc."""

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


def make_sampler():
    return WindowsRssSampler() if os.name == "nt" else LinuxRssSampler()


def run_sampled(argv, env, cwd, timeout, stdout_path, stderr_path, sampler):
    started = time.monotonic()
    peak_bytes = 0
    samples = 0
    with stdout_path.open("wb") as stdout, stderr_path.open("wb") as stderr:
        process = subprocess.Popen(argv, env=env, cwd=cwd, stdout=stdout, stderr=stderr)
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
                    process.kill()
                    process.wait()
                    raise TimeoutError(f"command timed out after {timeout}s: {argv}")
                time.sleep(RSS_INTERVAL_SECONDS)
            exit_code = process.wait()
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
    elapsed = time.monotonic() - started
    return exit_code, elapsed, peak_bytes, samples


def resolve_leaf(manifest, name):
    hits = []
    for directory in manifest["link_directories"]:
        candidate = Path(directory) / name
        if candidate.is_file():
            hits.append(candidate.resolve())
    assert len(hits) == 1, f"leaf library {name!r} must resolve uniquely within manifest roots: {hits}"
    return hits[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("core", "runtime", "manifest", "small-leaf", "large-leaf", "receipt"):
        parser.add_argument("--" + flag, type=Path, required=True)
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[6]
    receipt = args.receipt.resolve()
    receipt.mkdir(parents=True, exist_ok=False)
    manifest_path = args.manifest if args.manifest.is_absolute() else (repo / args.manifest)
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    tools = {item["role"]: item["path"] for item in manifest["files"]}

    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location(
        "identity_reader", repo / "docs/DevDocs/assets/23b/entry-20261213/probe-cli.py"
    )
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)

    source_path = repo / "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
    bun = shutil.which("bun")
    assert bun, "Bun not found"
    core = args.core.resolve()
    runtime = args.runtime.resolve()
    small_leaf = resolve_leaf(manifest, args.small_leaf.name)
    large_leaf = resolve_leaf(manifest, args.large_leaf.name)
    small_size = small_leaf.stat().st_size
    large_size = large_leaf.stat().st_size
    assert small_size > 0 and large_size > 0

    byte_refs = MAX_INPUT_BYTES // large_size + 1
    assert 1 + byte_refs <= MAX_INPUT_NODES, (byte_refs, MAX_INPUT_NODES)
    assert byte_refs <= MAX_SCRIPT_REFERENCES, byte_refs
    assert (byte_refs - 1) * large_size <= MAX_INPUT_BYTES < byte_refs * large_size
    byte_script = "GROUP ( " + " ".join([large_leaf.name] * byte_refs) + " )\n"
    assert len(byte_script.split()) <= MAX_SCRIPT_TOKENS

    node_refs = MAX_INPUT_NODES
    node_script = "GROUP ( " + " ".join([small_leaf.name] * node_refs) + " )\n"
    assert len(node_script.split()) <= MAX_SCRIPT_TOKENS
    assert 1 + node_refs == MAX_INPUT_NODES + 1

    token_refs = MAX_SCRIPT_TOKENS
    token_script = "GROUP ( " + " ".join([small_leaf.name] * token_refs) + " )\n"
    assert len(token_script.split()) == MAX_SCRIPT_TOKENS + 3
    assert len(token_script.split()) > MAX_SCRIPT_TOKENS

    rows = []
    summary = dict(
        schema_version=1,
        batch="23C-R8-CLI-QUOTA",
        platform=sys.platform,
        core_sha256=path_sha(core),
        runtime_sha256=path_sha(runtime),
        manifest_sha256=path_sha(manifest_path),
        plugin_sha256=path_sha(Path(tools["plugin"])),
        source_sha256=path_sha(source_path),
        limits=dict(
            inventory_search_roots=INVENTORY_SEARCH_ROOTS,
            inventory_entries=INVENTORY_ENTRIES,
            inventory_depth_root_zero=INVENTORY_DEPTH,
            inventory_bytes=INVENTORY_BYTES,
            link_input_nodes=MAX_INPUT_NODES,
            link_input_depth_including_root=32,
            link_input_bytes=MAX_INPUT_BYTES,
            lookup_probes=LOOKUP_PROBES,
            text_bytes=TEXT_BYTES,
            script_tokens=MAX_SCRIPT_TOKENS,
            script_references=MAX_SCRIPT_REFERENCES,
            build_budget_policy=BUILD_BUDGET_POLICY,
        ),
        fixture_leaves=dict(
            small=dict(name=small_leaf.name, bytes=small_size, path=str(small_leaf)),
            large=dict(name=large_leaf.name, bytes=large_size, path=str(large_leaf)),
        ),
        rss_sampling=dict(
            method="sum of process-tree resident set (Windows WorkingSetSize via Toolhelp/psapi, Linux VmRSS via /proc)",
            interval_ms=int(RSS_INTERVAL_SECONDS * 1000),
            lower_bound=True,
            note=(
                "interval_ms is the sleep after each scan, not the effective sample period (observed ~55-58 ms on "
                "Windows and ~26.6-26.7 ms on WSL); polled tree working set/RSS is a lower bound on peak memory: "
                "spikes between samples, short-lived helper processes, non-resident pages and kernel/page-cache "
                "memory are not included; shared pages may be counted more than once across processes."
            ),
        ),
        inventory=dict(
            roots=list(manifest["link_directories"]),
            files_per_root=[],
            not_run=[
                dict(
                    quota="inventory-search-roots",
                    limit=INVENTORY_SEARCH_ROOTS,
                    reason="fixed SDK manifest supplies 4 (Windows) / 2 (WSL) roots; the CLI exposes no option/env to add link search roots and modifying the manifest or product is out of scope",
                ),
                dict(
                    quota="inventory-entries",
                    limit=INVENTORY_ENTRIES,
                    reason="exceeding 20,000 entries requires writing synthetic entries into the fixed SDK search roots or changing the manifest/product",
                ),
                dict(
                    quota="inventory-depth",
                    limit=INVENTORY_DEPTH,
                    reason="exceeding 16 directory levels requires writing deep trees into the fixed SDK search roots or changing the manifest/product",
                ),
                dict(
                    quota="inventory-bytes",
                    limit=INVENTORY_BYTES,
                    reason="exceeding 2 GiB of inventory reads requires placing >2 GiB of files into the fixed SDK roots, which would modify the fixed environment and consume disk",
                ),
            ],
        ),
        records=rows,
        complete=False,
    )

    def save():
        write_json(receipt / "summary.json", summary)

    save()
    sampler = make_sampler()
    with tempfile.TemporaryDirectory(prefix="xiao-r8-cli-quota-") as temp:
        work = Path(temp).resolve()
        assert not any((path / "config.xiao").exists() for path in (work, *work.parents))
        env = dict(os.environ, XIAO_HOME=str(work / "home"), NO_COLOR="1")
        for role, key in (
            ("clang", "XIAO_CLANG"),
            ("llvm-as", "XIAO_LLVM_AS"),
            ("llc", "XIAO_LLC"),
            ("opt", "XIAO_OPT"),
        ):
            env[key] = tools[role]
        source = work / "sub-iterator.xiao"
        shutil.copyfile(source_path, source)
        suffix = ".exe" if os.name == "nt" else ""
        output = work / f"sub-iterator{suffix}"

        def build(case, candidate_core, candidate_runtime, target):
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
            overrides = dict(
                XIAO_CORE_PATH=str(candidate_core.resolve()),
                XIAO_RUNTIME_LIBRARY=str(candidate_runtime.resolve()),
            )
            exit_code, elapsed, peak_bytes, samples = run_sampled(
                argv,
                env | overrides,
                work,
                380,
                receipt / f"{case}.stdout.log",
                receipt / f"{case}.stderr.log",
                sampler,
            )
            row = dict(
                case=case,
                argv=argv,
                overrides=overrides,
                exit=exit_code,
                elapsed_seconds=round(elapsed, 3),
                rss_sampled_peak_bytes=peak_bytes,
                rss_sampled_peak_kib=round(peak_bytes / 1024, 1),
                rss_samples=samples,
            )
            rows.append(row)
            save()
            response = json.loads((receipt / f"{case}.stdout.log").read_text(encoding="utf-8"))
            error = response.get("error") or {}
            row.update(code=error.get("code", response.get("code")), stage=error.get("phase"))
            save()
            return row, response

        def run_binary(case, target):
            result = subprocess.run([str(target)], cwd=work, capture_output=True, timeout=15)
            (receipt / f"{case}.run.stdout.log").write_bytes(result.stdout)
            (receipt / f"{case}.run.stderr.log").write_bytes(result.stderr)
            return dict(
                exit=result.returncode,
                stdout_hex=result.stdout.hex(),
                stderr_hex=result.stderr.hex(),
            )

        baseline_core_sha = path_sha(core)
        row, response = build("baseline-miss", core, runtime, output)
        assert row["exit"] == 0, row
        published = json.loads(response["value"]["value"])
        identity = helper.embedded(output)
        write_json(receipt / "baseline-miss.identity.json", identity)
        row.update(
            cache_hit=published["cache_hit"],
            identity_sha256=published["identity_sha256"],
            exe_sha256=path_sha(output),
            run=run_binary("baseline-miss", output),
            status="success",
        )
        save()
        assert published["published"] and row["cache_hit"] is False, row
        assert row["run"] == dict(exit=0, stdout_hex="310a", stderr_hex=""), row
        assert identity["core_sha256"] == baseline_core_sha
        assert identity["budget_policy"] == BUILD_BUDGET_POLICY
        baseline_exe_sha = row["exe_sha256"]
        baseline_run = row["run"]
        cache_after_miss = cache_snapshot(work)
        assert cache_after_miss, "expected success cache after baseline miss"
        inventory_counts = [len(root["files"]) for root in identity["runtime_link_inputs"]["sdk_crt_search_inputs"]]
        summary["inventory"]["files_per_root"] = inventory_counts
        summary["baseline_cache_files"] = cache_after_miss
        save()

        row, response = build("baseline-hit", core, runtime, output)
        assert row["exit"] == 0, row
        published = json.loads(response["value"]["value"])
        identity_hit = helper.embedded(output)
        write_json(receipt / "baseline-hit.identity.json", identity_hit)
        row.update(
            cache_hit=published["cache_hit"],
            identity_sha256=published["identity_sha256"],
            exe_sha256=path_sha(output),
            run=run_binary("baseline-hit", output),
            status="success",
        )
        save()
        assert published["published"] and row["cache_hit"] is True, row
        assert row["identity_sha256"] == rows[0]["identity_sha256"]
        assert row["exe_sha256"] == baseline_exe_sha
        assert row["run"] == baseline_run
        assert identity_hit == identity, "cached identity drifted from baseline"
        assert cache_snapshot(work) == cache_after_miss, "cache hit changed cache files"
        row["identity_matches_baseline"] = True
        row["cache_unchanged"] = True
        save()

        def rejected(case, script_text, expected_stage, fixture_meta):
            runtime_dir = work / "synthetic" / case
            runtime_dir.mkdir(parents=True)
            libname = "xiao_runtime.lib" if os.name == "nt" else "libxiao_runtime.a"
            fixture = runtime_dir / libname
            fixture.write_text(script_text, encoding="utf-8", newline="\n")
            fixture_meta = dict(
                fixture_meta,
                fixture_bytes=fixture.stat().st_size,
                fixture_sha256=path_sha(fixture),
                expected_stage=expected_stage,
            )
            previous_sha = path_sha(output)
            cached = cache_snapshot(work)
            assert cached, "expected populated success cache before rejection"
            assert previous_sha == baseline_exe_sha
            row, _ = build(case, core, fixture, output)
            after_sha = path_sha(output)
            cache_after = cache_snapshot(work)
            ir_files = [str(path.relative_to(work)) for path in list(work.rglob("*.ll")) + list(work.rglob("*.bc"))]
            staging = [str(path.relative_to(work)) for path in work.glob(".xiao-obf-*")]
            run_after = run_binary(case, output)
            row.update(
                fixture=fixture_meta,
                old_exe_sha256_before=previous_sha,
                old_exe_sha256_after=after_sha,
                no_ir=not ir_files,
                no_new_ir_or_bc=not ir_files,
                cache_unchanged=cache_after == cached,
                staging_clean=not staging,
                old_exe_run=run_after,
            )
            save()
            assert (row["exit"], row["code"], row["stage"]) == (2, "X11-CLI-OBF-007", expected_stage), row
            assert after_sha == previous_sha, row
            assert cache_after == cached, row
            assert not ir_files and not staging, row
            assert run_after == baseline_run, row
            row["status"] = "rejected"
            save()

        rejected(
            "input-bytes",
            byte_script,
            "identity-resource-budget",
            dict(
                kind="repeated-large-leaf-references",
                leaf_name=large_leaf.name,
                leaf_bytes=large_size,
                references=byte_refs,
                accepted_references=byte_refs - 1,
                accepted_bytes=(byte_refs - 1) * large_size,
                next_file_bytes=large_size,
                max_bytes=MAX_INPUT_BYTES,
                expected_nodes=1 + byte_refs,
            ),
        )

        rejected(
            "graph-nodes",
            node_script,
            "identity-resource-budget",
            dict(
                kind="repeated-small-leaf-references",
                leaf_name=small_leaf.name,
                leaf_bytes=small_size,
                references=node_refs,
                root_nodes=1,
                expected_expanded_nodes=1 + node_refs,
                max_nodes=MAX_INPUT_NODES,
            ),
        )

        rejected(
            "script-tokens",
            token_script,
            "link-script-token-budget",
            dict(
                kind="tokenized-script",
                leaf_name=small_leaf.name,
                references_in_fixture=token_refs,
                tokens_in_fixture=len(token_script.split()),
                max_tokens=MAX_SCRIPT_TOKENS,
            ),
        )

    leftovers = [
        item
        for item in os.listdir(tempfile.gettempdir())
        if item.startswith("xiao-r8-cli-quota-")
    ]
    summary["temporary_directory_removed"] = not work.exists()
    summary["leftover_temp_directories"] = leftovers
    assert summary["temporary_directory_removed"] and not leftovers, leftovers
    summary["complete"] = True
    save()


if __name__ == "__main__":
    main()
