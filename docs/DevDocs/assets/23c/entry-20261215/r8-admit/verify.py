"""Offline verification of the R8 actual-CLI receipts and syscall witnesses."""

import argparse
from collections import Counter
from decimal import Decimal
import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import runpy
import subprocess

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
OLD = HERE.parent / "r8-inventory"
HEAD = "c5f339ee352b0786019746f634f5d513a3866022"
MANIFEST = "core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json"
SOURCE = "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
DOMAIN = "xiao.obfuscation.v1"
BYTES = 2**31
CAP = 2**20
LIMIT = 65_536
OK = (0, None, None)
OVER = (2, "X11-CLI-OBF-007", "identity-resource-budget")
MISSING = (2, "X11-CLI-OBF-003", "unresolved-or-ambiguous-link-library")
EXPECTED = {
    "roots-64": OK,
    "roots-64-hit": OK,
    "bytes-over": OVER,
    "entries-20000": OK,
    "depth-16": OK,
    "bytes-exact": OK,
    "lookups-all-missing": MISSING,
    "lookups-65536": OK,
    "lookups-over": OVER,
    "roots-65": OVER,
}
PROBE_FILES = ("summary.json", "baseline-miss.identity.json", "verify.py")
ORDINARY_LIBS = ("gcc_s", "util", "rt", "pthread", "m", "dl", "c")
EMPTY = hashlib.sha256(b"").hexdigest()
EMPTY_AR = hashlib.sha256(b"!<arch>\n").hexdigest()


def frozen_git(*args):
    return subprocess.check_output(["git", "-C", REPO, *args], timeout=180)


def digest(value):
    return hashlib.sha256(value).hexdigest()


def sha256(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def lf(data):
    return data.replace(b"\r\n", b"\n")


def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode()


def load(path):
    return json.loads(path.read_bytes())


def raw(path):
    data = path.read_bytes()
    return gzip.decompress(data) if path.suffix == ".gz" else data


def sha_zeros(n):
    h = hashlib.sha256()
    block = bytes(CAP)
    whole, tail = divmod(n, CAP)
    for _ in range(whole):
        h.update(block)
    h.update(block[:tail])
    return h.hexdigest()


def check_fixed(receipt, summary):
    archive = frozen_git("-c", "core.autocrlf=false", "-c", "core.eol=lf", "archive",
                         "--format=tar", HEAD, "--", ".cargo/config.toml", "core/rust", "stdlib")
    assert digest(archive) == summary["archive_sha256"]
    manifest_bytes = frozen_git("show", f"{HEAD}:{MANIFEST}")
    manifest = json.loads(manifest_bytes)
    assert lf((REPO / MANIFEST).read_bytes()) == manifest_bytes
    assert manifest["llvm"] == "23.1.7"
    assert summary["fixed_manifest_sha256"] == digest(manifest_bytes)
    assert summary["materials_sha256"] == {v["path"]: v["sha256"] for v in manifest["files"]}
    assert list(summary["prior_evidence"]) == list(PROBE_FILES)
    for name in PROBE_FILES:
        data = lf((OLD / name).read_bytes())
        pinned = lf(frozen_git("show", f"{HEAD}:{OLD.relative_to(REPO).as_posix()}/{name}"))
        assert data == pinned and digest(data) == summary["prior_evidence"][name], name
    prior, old_identity, _ = runpy.run_path(str(OLD / "verify.py"))["check_receipt"](OLD)
    for key in ("runtime_path", "runtime_sha256", "source_sha256", "materials_sha256"):
        assert summary[key] == prior[key], key
    assert summary["source"] == SOURCE
    assert digest(frozen_git("show", f"{HEAD}:{SOURCE}")) == summary["source_sha256"]
    assert digest((REPO / SOURCE).read_bytes()) == summary["source_sha256"]
    assert summary["fixed_materials_unchanged"] is True

    inventory = load(receipt / "fixed-inventory.json")
    fixed = inventory["roots"]
    old_link = old_identity["runtime_link_inputs"]
    assert [r["root"] for r in fixed] == manifest["link_directories"]
    assert [len(r["files"]) for r in fixed] == [2328, 226]
    charged = 0
    byte_count = 0
    for r, old_root in zip(fixed, old_link["sdk_crt_search_inputs"][-2:], strict=True):
        assert {item[0] for item in r["files"]} == {item["name"] for item in old_root["files"]}
        paths = [*(item[0] for item in r["files"]), *r["directories"], *r["skipped_aliases"]]
        assert len(paths) == len(set(paths))
        assert all(not PurePosixPath(name).is_absolute() and
                   ".." not in PurePosixPath(name).parts for name in paths)
        assert all(type(size) is int and size >= 0 for _, _, size in r["files"])
        charged += len(paths)
        byte_count += sum(item[2] for item in r["files"])
    assert summary["fixed_inventory"] == {"nodes": charged, "bytes": byte_count, "files": [2328, 226]}
    for name, text in inventory["scripts"].items():
        original, = (item for item in old_link["native"] if item["argument"] == f"-l{name}")
        assert digest(text.encode()) == original["input"]["sha256"]
    assert set(inventory["scripts"]) == {"gcc_s", "m", "c"}
    current_fixed = []
    for r in fixed:
        hashes = {}
        for relative, resolved, size in r["files"]:
            path = Path(resolved)
            if not path.is_file() or path.stat().st_size != size:
                current_fixed = None
                break
            hashes[relative] = sha256(path)
        if current_fixed is None:
            break
        current_fixed.append(hashes)
    return manifest, fixed, old_identity, current_fixed


def check_candidates(receipt, summary, manifest):
    root = PurePosixPath(summary["work_root"])
    assert root.parent == PurePosixPath("/root") and root.name.startswith("xiao-r8-admit-")
    fixtures = [str(root / f"fixture-{i:02}") for i in range(63)]
    dirs = [fixtures[0], *manifest["link_directories"], *fixtures[1:62]]
    assert set(summary["candidates"]) == {"64", "65"}
    for profile, roots in (("64", dirs), ("65", [*dirs, fixtures[62]])):
        c = summary["candidates"][profile]
        assert c["manifest"] == f"linux-{profile}.json" and c["log"] == f"cargo-{profile}.log"
        manifest_path = receipt / c["manifest"]
        assert digest(manifest_path.read_bytes()) == c["manifest_sha256"]
        assert load(manifest_path) == dict(manifest, link_directories=roots)
        assert len(set(roots)) == len(roots) == int(profile)
        assert c["core_path"] == str(root / f"core-{profile}")
        assert c["exit"] == 0 and c["elapsed_seconds"] > 0
        assert c["cwd"] == str(root / "xiao")
        assert c["argv"] == ["cargo", "build", "--locked", "--offline", "--manifest-path",
                             str(root / "xiao/core/rust/Cargo.toml"), "-p", "xiao-driver",
                             "--bin", "xiao-core", "-j", "2"]
        cargo = (receipt / c["log"]).read_bytes().splitlines()
        assert any(b"Finished " in line for line in cargo) and json.loads(cargo[-1]) == c
    assert summary["candidates"]["64"]["core_sha256"] != summary["candidates"]["65"]["core_sha256"]
    cleanup = load(receipt / "cleanup.json")
    assert cleanup == {"work_root": str(root), "removed": True,
                       "shared_target": "/root/23c6-build/target", "shared_target_reused": True}
    for path in (Path(cleanup["work_root"]),):
        assert not path.exists(), path
    return root, dirs


def check_success(receipt, summary, row, message, old_identity, current_fixed):
    name = row["case"]
    assert message["type"] == "result" and message["exit_name"] == "success"
    assert message["operation"] == "build" and message["diagnostics"] == []
    assert message["value"]["kind"] == "obfuscation"
    hit = name == "roots-64-hit"
    token = json.loads(message["value"]["value"])
    identity_path = receipt / row["identity_file"]
    assert identity_path.name in {f"{name}.identity.json", f"{name}.identity.json.gz"}
    payload = raw(identity_path)
    key = digest(payload)
    ident = json.loads(payload)
    assert canonical(ident) == payload
    assert token == {"cache_hit": hit, "domain": DOMAIN, "identity_sha256": key,
                     "parameters_version": 1, "passes": ["sub"], "pipeline": ident["pipeline"],
                     "published": True}
    assert row["cache_hit"] is hit and row["after"]["identity_sha256"] == key
    assert ident["core_sha256"] == summary["candidates"]["64"]["core_sha256"]
    assert ident["source_sha256"] == summary["source_sha256"]
    for field in ("domain", "config", "budget_policy", "tools", "target", "optimization",
                  "pipeline", "source_ir_sha256", "startup_sha256", "report", "final_ir_sha256"):
        assert ident[field] == old_identity[field], (name, field)
    link = ident["runtime_link_inputs"]
    is_lookup = name == "lookups-65536"
    old_link = old_identity["runtime_link_inputs"]
    for field in ("components", "archives", "before", "after"):
        assert link[field] == old_link[field], (name, field)
    fixed = old_link["sdk_crt_search_inputs"][-2:]
    assert len(link["sdk_crt_search_inputs"]) == 64
    inventory = [{f["name"]: f["sha256"] for f in item["files"]} for item in
                 link["sdk_crt_search_inputs"]]
    new_fixed = link["sdk_crt_search_inputs"][1:3]
    for item, old_item in zip(new_fixed, fixed, strict=True):
        assert [f["name"] for f in item["files"]] == [f["name"] for f in old_item["files"]]
    if current_fixed is not None:
        for item, actual in zip(new_fixed, current_fixed, strict=True):
            assert {f["name"]: f["sha256"] for f in item["files"]} == actual
    assert (link["native"][:-1] if is_lookup else link["native"]) == (
        old_link["native"][:-1] if is_lookup else old_link["native"])

    exe = row["after"]["exe_sha256"]
    entry = {"domain": DOMAIN, "key": key, "identity": ident, "exe_sha256": exe,
             "success": True, "map_sha256": None}
    expected_cache = {f"{key}/artifact": exe, f"{key}/success.json": digest(canonical(entry))}
    before = row["before"]["cache"]
    if hit:
        assert row["before"] == row["after"] and expected_cache == before
    else:
        assert key + "/artifact" not in before
        assert row["after"]["cache"] == before | expected_cache
    return (inventory, link)


def trace_lines(receipt, summary, row):
    trace = row["trace"]
    name = row["case"]
    files = trace["files"]
    assert files == [f"{name}.trace-{i:02}.log.gz" for i in range(len(files))] and files
    lines = b"".join(raw(receipt / f) for f in files).decode("utf-8").splitlines()
    assert len(lines) == trace["retained_lines"] and trace["core_pid"] > 0
    assert not any("<unfinished" in line or "resumed>" in line for line in lines)
    core = summary["candidates"][row["candidate"]]["core_path"]
    assert sum(f'execve("{core}",' in line and " = 0" in line for line in lines) == 1
    cmd = row["trace_argv"]
    assert cmd[-len(row["argv"]):] == row["argv"] and "-f" in cmd and "-ff" not in cmd
    assert "-ttt" in cmd
    return lines


def check_reads(lines, row, size):
    fixture = row["fixture"]
    path = fixture["sparse"]["path"]
    block = 65_536
    assert fixture["sparse"]["st_size"] == size and fixture["sparse"]["st_blocks"] == 0
    calls = []
    for line in lines:
        found = re.search(rf'\bread\(\d+<{re.escape(path)}>, .*?, (\d+)\)\s+= (\d+)', line)
        if found:
            calls.append((Decimal(line.split()[0]), *map(int, found.groups())))
    whole, tail = divmod(size, block)
    read_sizes = [(block, block)] * whole + ([(tail, tail)] if tail else []) + [(1, 0)]
    passes = 1 if row["case"] == "bytes-over" else 2
    assert [(want, got) for _, want, got in calls] == read_sizes * passes, row["case"]
    proof = []
    for start in range(0, len(calls), len(read_sizes)):
        group = calls[start:start+len(read_sizes)]
        proof.append({"read_bytes": sum(got for _, _, got in group),
                      "read_calls": len(group), "first_read_unix": str(group[0][0]),
                      "eof_probe_unix": str(group[-1][0]),
                      "observed_span_seconds": float(group[-1][0] - group[0][0])})
    if passes == 1:
        after = fixture["tail"]["path"]
        assert fixture["tail"]["st_size"] == 1
        metadata = [line for line in lines if f'"{after}"' in line and
                    re.search(r"\b(statx|newfstatat)\(", line)]
        assert any(Decimal(line.split()[0]) >= calls[-1][0] and
                   re.search(r"\bst[x]?_size=1\b", line) and
                   "SYMLINK_NOFOLLOW" not in line for line in metadata), metadata[-5:]
        assert not any(after in line and re.search(r"\b(openat|read)\(", line) for line in lines)
    return proof


def check_lookups(rows, receipt, summary, dirs, fixed, lookup_link, lookup_inventory):
    fixed_names = {r["root"]: {file[0] for file in r["files"]} for r in fixed}

    def attempts(name):
        filenames = [(root, f"lib{name}.{ext}") for root in dirs for ext in ("so", "a")]
        return next(i for i, (root, f) in enumerate(filenames, 1)
                    if f in fixed_names.get(root, set()) or (root == dirs[0] and f == "libc.so"))

    base = {"gcc_s_filename": 64, "gcc_s_lgcc": attempts("gcc"),
            "runtime_ancestors": len(PurePosixPath(summary["runtime_path"]).parents),
            **{name: attempts(name) for name in ORDINARY_LIBS}}
    assert summary["lookup_base"] == base
    repeats, pad = divmod(LIMIT - sum(base.values()), 128)
    assert 0 < repeats < 512 and 0 < pad < 128
    pad_names = [f"{d}/libxiao_r8_admit_pad.{ext}" for d in dirs for ext in ("so", "a")][:pad]
    hit_names = [f"{d}/libxiao_r8_admit_hit.{ext}" for d in dirs for ext in ("so", "a")]
    all_missing = [f"{d}/libxiao_r8_admit_missing.{ext}" for d in dirs for ext in ("so", "a")]
    script_values = {}
    probe_counts = {}
    for name in ("lookups-all-missing", "lookups-65536", "lookups-over"):
        row = rows[name]
        f = row["fixture"]
        control = name == "lookups-all-missing"
        over = name == "lookups-over"
        tokens = ["-lxiao_r8_admit_missing"] * 513 if control else (
            ["-lxiao_r8_admit_hit"] * repeats + ["-lxiao_r8_admit_pad"] +
            (["-lxiao_r8_admit_missing"] if over else []))
        script = "INPUT ( " + dirs[1] + "/libc.so " + " ".join(tokens) + " )\n"
        assert f["script_path"] == dirs[0] + "/libc.so"
        assert f["script_text"] == script
        assert f["script_tokens"] == len(tokens) + 4 < 16_384 and len(tokens) + 1 < 4096
        assert f["script_bytes"] == len(script.encode()) < CAP
        assert (f["late_hits"], f["padding_hits"], f["missing_refs"]) == (
            (0, 0, 513) if control else (repeats, 1, int(over)))
        assert f["pad_root"] + "/" + f["pad_archive"] == pad_names[-1]
        assert f["empty_archive_bytes"] == 8
        script_values[name] = digest(script.encode())
        named = []
        for line in trace_lines(receipt, summary, row):
            found = re.search(r'"([^"]+/libxiao_r8_admit_(?:hit|pad|missing)\.(?:so|a))"', line)
            if not found or "SYMLINK_NOFOLLOW" in line:
                continue
            path = found[1]
            if re.search(r"\s+= -1 ENOENT\b", line):
                named.append((path, False))
            elif re.search(r"\s+= 0(?:\s|$)", line):
                # Follow-up metadata reads of the resolved archive repeat the successful hit.
                if not named or named[-1] != (path, True):
                    named.append((path, True))
            else:
                raise AssertionError(line)
        hit_tier = [(p, p == hit_names[-1]) for p in hit_names]
        pad_tier = [(p, p == pad_names[-1]) for p in pad_names]
        # Each directory_identity pass hashes the existing pad/hit archives
        # before resolution probes start, yielding two success metadata calls.
        inventory_tier = [(pad_names[-1], True), (hit_names[-1], True)]
        probes_tier = hit_tier * repeats + pad_tier
        if control:
            raw_expected = inventory_tier + [(p, False) for p in all_missing]
        elif over:
            raw_expected = inventory_tier + probes_tier
        else:
            raw_expected = inventory_tier + probes_tier + inventory_tier + probes_tier
        # The named parser collapses consecutive identical successful metadata
        # probes (for example the pad archive hashed at the end of a pass and
        # again at the start of the next directory_identity pass).
        expected = []
        for item in raw_expected:
            if item[1] and expected and expected[-1] == item:
                continue
            expected.append(item)
        assert named == expected, (name, len(named), len(expected))
        probe_counts[name] = len(named)
    wrap = lookup_link["native"][-1]
    assert wrap["argument"] == "-lc" and wrap["input"]["sha256"] == script_values["lookups-65536"]
    refs = wrap["input"]["references"]
    assert len(refs) == repeats + 2
    old_c = load(OLD / "baseline-miss.identity.json")["runtime_link_inputs"]["native"][-1]["input"]
    assert refs[0] == old_c and refs[1:] == [{"references": [], "residual": None,
                                             "sha256": EMPTY_AR}] * (repeats + 1)
    expected = {dirs[0] + "/libc.so": script_values["lookups-65536"],
                hit_names[-1]: EMPTY_AR, pad_names[-1]: EMPTY_AR}
    actual = {d + "/" + name: sha for i, d in enumerate(dirs) if i not in (1, 2)
              for name, sha in lookup_inventory[i].items()}
    assert actual == expected
    return {"ordinary_per_evaluation": sum(base.values()), "late_hits": repeats, "padding": pad,
            "named_syscall_witnesses": probe_counts}


def check_receipt(receipt):
    summary = load(receipt / "summary.json")
    assert (summary["schema_version"], summary["batch"], summary["head"], summary["checkout_head"],
            summary["platform"]) == (1, "23C-R8-ADMIT", HEAD, HEAD, "WSL Linux x86_64")
    assert summary["complete"] is True and summary["release_authorized"] is False
    assert set(summary["not_run"]) == {"fla", "macos_cli", "windows_cli"}
    assert all(summary["not_run"].values())
    assert summary["rss_sampling"]["lower_bound"] is True and summary["rss_sampling"]["sleep_ms"] == 25
    for f in receipt.iterdir():
        assert f.is_file() and not f.is_symlink() and f.stat().st_size < CAP, f
    receipts = summary["artifacts"]
    for name, sha in receipts.items():
        assert Path(name).name == name and digest((receipt / name).read_bytes()) == sha, name
    manifest, fixed, old_identity, current_fixed = check_fixed(receipt, summary)
    root, dirs = check_candidates(receipt, summary, manifest)
    assert list(row["case"] for row in summary["records"]) == list(EXPECTED)
    rows = {row["case"]: row for row in summary["records"]}
    after = {"exe_sha256": None, "cache": {}, "temps": [], "identity_sha256": None}
    outputs = {}
    fixed_reference = None
    for name, row in rows.items():
        profile = "65" if name == "roots-65" else "64"
        assert row["candidate"] == profile and row["cwd"] == str(root / "cli")
        assert row["argv"][0] == "/root/23b2-tools/bun-linux-x64/bun"
        assert row["argv"][1].endswith("/cli/ts/src/main.ts")
        assert row["argv"][2:] == ["build", "sub-iterator.xiao", "-o", "sub-iterator",
                                   "-O0", "-sub", "--obf-seed", "1", "--json"]
        assert row["fla"] == "not_run" and 0 < row["elapsed_seconds"] < 300
        assert 0 < row["core_rss_peak_kib"] <= row["rss_peak_kib"] and row["rss_samples"] > 0
        code = (row["exit"], row["code"], row["stage"])
        assert code == EXPECTED[name], (name, code, EXPECTED[name])
        message = load(receipt / f"{name}.stdout.log")
        assert message["exit_code"] == row["exit"]
        assert row["run"] == {"argv": [str(root / "cli/sub-iterator")], "exit": 0,
                              "stdout_hex": "310a", "stderr_hex": ""}
        assert row["before"] == after and row["after"]["temps"] == []
        after = row["after"]
        assert re.fullmatch(r"[0-9a-f]{64}", after["exe_sha256"])
        assert re.fullmatch(r"[0-9a-f]{64}", after["identity_sha256"])
        if code == OK:
            assert row["status"] == "success"
            outputs[name] = check_success(
                receipt, summary, row, message, old_identity, current_fixed
            )
            fixed_now = outputs[name][1]["sdk_crt_search_inputs"][1:3]
            if fixed_reference is None:
                fixed_reference = fixed_now
            else:
                assert fixed_now == fixed_reference
        else:
            assert row["status"] == "rejected" and message["type"] == "error"
            assert (message["error"]["code"], message["error"]["phase"]) == code[1:]
            assert row["before"] == after and after["cache"]
            assert "identity_file" not in row and "cache_hit" not in row
        assert {f"{name}.stdout.log", f"{name}.stderr.log"} <= receipts.keys()

    for name, count in (("roots-64", 64), ("roots-64-hit", 64), ("roots-65", 65)):
        assert rows[name]["fixture"] == {"roots": count, "empty_fixture_roots": count-2}
    assert all(not f for i, f in enumerate(outputs["roots-64"][0]) if i not in (1, 2))
    root_trace = trace_lines(receipt, summary, rows["roots-65"])
    assert not any(dirs[0] in line for line in root_trace)

    entries = rows["entries-20000"]["fixture"]
    assert entries["fixed_entries"] == summary["fixed_inventory"]["nodes"]
    assert entries["fixed_entries"] + entries["fixture_entries"] == 20_000
    assert outputs["entries-20000"][0][0] == {f"e{i:05}": EMPTY for i in range(entries["fixture_entries"])}
    depth = rows["depth-16"]["fixture"]
    leaf = "/".join([*(f"d{i:02}" for i in range(1, 17)), "leaf"])
    assert depth == {"root": dirs[0], "depth": 16, "leaf": leaf}
    assert outputs["depth-16"][0][0] == {leaf: EMPTY}

    over, exact = rows["bytes-over"], rows["bytes-exact"]
    assert over["fixture"]["fixed_bytes_before"] == 0
    assert over["fixture"]["sparse"]["path"] == dirs[0] + "/a-sparse.bin"
    assert over["fixture"]["tail"]["path"] == dirs[0] + "/z-over.bin"
    before = summary["fixed_inventory"]["bytes"]
    assert exact["fixture"]["fixed_bytes_before"] == before and 0 < before < BYTES
    assert exact["fixture"]["sparse"]["path"] == dirs[-1] + "/sparse-at-budget.bin"
    assert outputs["bytes-exact"][0][-1] == {"sparse-at-budget.bin": sha_zeros(BYTES-before)}
    for name, (inventory, _) in outputs.items():
        extras = [i for i, item in enumerate(inventory) if item and i not in (1, 2)]
        if name in ("entries-20000", "depth-16"):
            assert extras == [0]
        elif name == "bytes-exact":
            assert extras == [63]
    read_proof = {
        over["case"]: check_reads(trace_lines(receipt, summary, over), over, BYTES),
        exact["case"]: check_reads(trace_lines(receipt, summary, exact), exact, BYTES-before),
    }
    lookup_inventory, lookup_link = outputs["lookups-65536"]
    lookup_proof = check_lookups(rows, receipt, summary, dirs, fixed, lookup_link, lookup_inventory)
    return {"status": "ok", "cases": len(rows), "byte_reads": read_proof,
            "lookup_probes": lookup_proof, "receipt_files_hashed": len(receipts)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    args = parser.parse_args()
    assert __debug__, "verification requires active assertions"
    for py in (HERE / "probe.py", HERE / "verify.py"):
        assert b"\r" not in py.read_bytes() and py.read_bytes().endswith(b"\n"), py
    print(json.dumps(check_receipt(args.receipt.resolve()), ensure_ascii=False))


if __name__ == "__main__":
    main()
