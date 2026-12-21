"""Exercise exact-graph receipt binding, trace reads, cache windows and cleanup."""

import base64
import gzip
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile
from uuid import uuid4

sys.dont_write_bytecode = True

import verify as verifier
from framework import BATCH, HEAD, HERE, REPO, prepare
import probe

parse = verifier.parse
require = verifier.require
sha = verifier.sha
canonical = verifier.canonical


def write_json(path, value):
    path.write_bytes(canonical(value) + b"\n")


def change_summary(root, fields, value):
    path = root / "summary.json"
    summary = parse(path.read_bytes())
    current = summary
    for key in fields[:-1]:
        current = current[key]
    current[fields[-1]] = value
    write_json(path, summary)


def change_artifact(root, name, edit, *, indexed=True):
    path = root / name
    updated = edit(path.read_bytes())
    path.write_bytes(updated)
    if indexed:
        index = "supporting_artifacts" if name in verifier.SUPPORT | verifier.PUBLICATION_SUPPORT else "artifacts"
        change_summary(root, (index, name), sha(updated))


def case_row(root, case):
    summary = parse((root / "summary.json").read_bytes())
    return summary, next(row for row in summary["records"] if row["case"] == case)


def refresh_identity_record(summary, name, encoded):
    raw = verifier.decode_gz_b64(encoded, name)
    summary["artifacts"][name] = sha(encoded)
    summary["identity_records"][name] = {
        "bytes": len(raw), "sha256": sha(raw), "encoded_gzip_base64_bytes": len(encoded)}


def change_gz_archive(root, name, edit_raw):
    path = root / name
    encoded = path.read_bytes()
    raw = verifier.decode_gz_b64(encoded, name)
    updated = edit_raw(raw)
    require(updated != raw, f"mutation did not change {name}")
    encoded = probe.encode_gz(updated)
    path.write_bytes(encoded)
    summary = parse((root / "summary.json").read_bytes())
    if name in summary["identity_records"]:
        refresh_identity_record(summary, name, encoded)
    elif name == "fixture-scripts.json.gz.b64":
        summary["artifacts"][name] = sha(encoded)
        summary["fixture_scripts_archive"] = {"bytes": len(updated), "sha256": sha(updated)}
    else:
        summary["artifacts"][name] = sha(encoded)
    write_json(root / "summary.json", summary)


def edit_identity(root, group, edit):
    def apply(raw):
        payload = raw[:-1]
        obj = parse(payload)
        edit(obj)
        return canonical(obj) + b"\n"
    change_gz_archive(root, f"{group}.identity.json.gz.b64", apply)


def edit_success(root, group, edit):
    def apply(raw):
        payload = raw[:-1]
        obj = parse(payload)
        edit(obj)
        return canonical(obj) + b"\n"
    change_gz_archive(root, f"{group}.success.json.gz.b64", apply)


def edit_fixture_scripts(root, edit):
    name = "fixture-scripts.json.gz.b64"
    path = root / name
    raw = verifier.decode_gz_b64(path.read_bytes(), name)
    docs = parse(raw)
    edited = {key: value for key, value in docs.items()}
    edit(edited)
    payload = probe.common.rust_json(edited) + b"\n"
    encoded = probe.encode_gz(payload)
    path.write_bytes(encoded)
    summary = parse((root / "summary.json").read_bytes())
    summary["artifacts"][name] = sha(encoded)
    summary["fixture_scripts_archive"] = {"bytes": len(payload), "sha256": sha(payload)}
    meta = {}
    for key, text in edited.items():
        data = text.encode()
        parsed = verifier.parse_script(text)
        meta[key] = {"bytes": len(data), "sha256": sha(data), "tokens": parsed["tokens"],
                     "references": len(parsed["references"])}
    summary["fixture_scripts"] = meta
    write_json(root / "summary.json", summary)


def change_trace(root, case, edit):
    summary, row = case_row(root, case)
    name = f"{case}.trace.gz.b64"
    path = root / name
    raw = gzip.decompress(base64.b64decode(path.read_bytes()))
    updated = edit(raw.decode().splitlines(), row, summary)
    raw = ("\n".join(updated) + "\n").encode()
    data = probe.common.encoded(raw)
    path.write_bytes(data)
    row["trace"] = {"lines": len(updated), "raw_bytes": len(raw), "sha256": sha(raw)}
    summary["artifacts"][name] = sha(data)
    write_json(root / "summary.json", summary)


def change_stdout(root, case, edit):
    summary, row = case_row(root, case)
    name = f"{case}.stdout.log"
    updated = edit((root / name).read_bytes())
    require(updated != (root / name).read_bytes(), f"mutation did not change {case} stdout")
    (root / name).write_bytes(updated)
    row["stdout"] = updated.decode()
    summary["artifacts"][name] = sha(updated)
    write_json(root / "summary.json", summary)


def trace_line(case, selector, edit):
    def mutate(lines, row, summary):
        needle = next(index for index, line in enumerate(lines) if selector(line, row, summary))
        lines[needle:needle + 1] = edit(lines[needle])
        return lines

    return lambda root: change_trace(root, case, mutate)


def sampled(line, row):
    return int(line.split(" ", 1)[0]) in row["rss"]["core_tids"]


def leaf_read(line, row, _summary):
    return sampled(line, row) and " read(" in line and "/g-leaf.o>" in line and " = 448 <" in line


def leaf_eof(line, row, _summary):
    return sampled(line, row) and " read(" in line and "/g-leaf.o>" in line and " = 0 <" in line


def core_digest_line(line, row, _summary):
    return sampled(line, row) and " read(" in line and "/xiao-core>" in line and '""...' in line


def script_fingerprint_line(line, row, _summary):
    size = row["witness"]["script_text_bytes"]
    return sampled(line, row) and " read(" in line and "graph-runtime.a>" in line and f", {size}) = {size} <" in line


def noncore_read(line, row, _summary):
    return not sampled(line, row) and " read(" in line


def linker_exec(line, row, _summary):
    return " execve(" in line and ("/ld.lld" in line or "/lld" in line)


def core_exec(line, row, _summary):
    return " execve(" in line and "xiao-core" in line


def change_namespace_mtime(root, group, select_mtime):
    path = root / "summary.json"
    summary = parse(path.read_bytes())
    rows = summary["records"]
    miss_name = verifier.GROUP_MISS[group]
    miss = next(row for row in rows if row["case"] == miss_name)
    mtime = select_mtime(miss)
    miss["after"]["cache"][verifier.DOMAIN]["mtime_ns"] = mtime
    for row in rows[rows.index(miss) + 1:]:
        for side in ("before", "after"):
            row[side]["cache"][verifier.DOMAIN]["mtime_ns"] = mtime
    write_json(path, summary)


def change_cache_entry_mtime(root, group, edit, *, artifact=True):
    path = root / "summary.json"
    summary = parse(path.read_bytes())
    rows = summary["records"]
    miss = next(row for row in rows if row["case"] == verifier.GROUP_MISS[group])
    key = sha(canonical(parse(verifier.decode_gz_b64(
        (root / f"{group}.identity.json.gz.b64").read_bytes(), "id")[:-1])))
    entry = f"{verifier.DOMAIN}/{key}"
    leaf = "artifact" if artifact else "success.json"
    for row in rows[rows.index(miss):]:
        for side in ("before", "after"):
            cache = row[side]["cache"]
            if f"{entry}/{leaf}" in cache:
                cache[f"{entry}/{leaf}"] = edit(cache[f"{entry}/{leaf}"], row, summary)
    write_json(path, summary)


def forge_cache_tree(root, node):
    path = root / "summary.json"
    summary = parse(path.read_bytes())
    key = sha(canonical(parse(verifier.decode_gz_b64(
        (root / "nodes.identity.json.gz.b64").read_bytes(), "id")[:-1])))
    namespace = verifier.DOMAIN
    entry = f"{namespace}/{key}"
    name = {"namespace": namespace, "entry": entry, "artifact": f"{entry}/artifact"}[node]
    for row in summary["records"]:
        for side in ("before", "after"):
            cache = row[side]["cache"]
            if name not in cache:
                continue
            if node == "artifact":
                cache[f"{name}/child"] = cache[name].copy()
            else:
                cache[name].update(bytes=1, sha256=sha(b"x"))
    write_json(path, summary)


def change_identity_mtime(root, group, edit):
    path = root / "summary.json"
    summary = parse(path.read_bytes())
    rows = summary["records"]
    key = sha(canonical(parse(verifier.decode_gz_b64(
        (root / f"{group}.identity.json.gz.b64").read_bytes(), "id")[:-1])))
    entry = f"{verifier.DOMAIN}/{key}"
    miss = next(row for row in rows if row["case"] == verifier.GROUP_MISS[group])
    for row in rows[rows.index(miss):]:
        for side in ("before", "after"):
            cache = row[side]["cache"]
            for leaf in (entry, f"{entry}/artifact", f"{entry}/success.json"):
                if leaf in cache and (leaf == entry or leaf.endswith("/artifact")):
                    cache[leaf] = edit(cache[leaf], miss)
    write_json(path, summary)


def change_row_snapshot(root, case, side, edit):
    summary, row = case_row(root, case)
    row[side] = edit(row[side], summary)
    write_json(root / "summary.json", summary)


def change_hit_publish_time(root):
    summary, row = case_row(root, "exact-4096-nodes-hit")
    old = row["before"]["exe"]["mtime_ns"] - 10**9
    row["after"]["exe"] = row["after"]["exe"] | {"mtime_ns": old}
    following = next(item for item in summary["records"] if item["case"] == "exact-32-depth")
    following["before"]["exe"] = following["before"]["exe"] | {"mtime_ns": old}
    write_json(root / "summary.json", summary)


def change_fixture(root, case, index, edit):
    summary, row = case_row(root, case)
    row["fixtures_before"] = [edit(item, i) for i, item in enumerate(row["fixtures_before"])]
    row["fixtures_after"] = [dict(item) for item in row["fixtures_before"]]
    summary["fixture_rows"][case] = row["fixtures_before"]
    write_json(root / "summary.json", summary)


def wrong_measured_core_size(root):
    path = root / "summary.json"
    data = parse(path.read_bytes())
    size = data["prepare"]["build"]["core"]["bytes"] + 1
    data["prepare"]["build"]["core"]["bytes"] = size
    data["core_after"]["bytes"] = size
    write_json(path, data)


def change_padding_prefix(data):
    prefix = base64.b64decode(data)
    return base64.b64encode(prefix[:-1] + bytes([prefix[-1] ^ 1])) + b"\n"


def wrong_trace_encoding(root):
    name = f"{verifier.probe.CASES[2]}.trace.gz.b64"

    def edit(data):
        raw = gzip.decompress(base64.b64decode(data))
        return base64.b64encode(gzip.compress(raw, compresslevel=9, mtime=1)) + b"\n"

    change_artifact(root, name, edit)


def insert_hit_linker(root, case):
    def mutate(lines, row, summary):
        epoch, ns = divmod(row["epoch_end_ns"] - 1_000_000, 10**9)
        stamp = f"{epoch}.{ns // 1000:06d}"
        linker = next(row["launched_argv"][i + 1] for i, item in enumerate(row["launched_argv"])
                      if item == "-P" and "/ld.lld" in row["launched_argv"][i + 1])
        return lines + [f'2147000000 {stamp} execve("{linker}", [...], 0x88 /* 2 vars */) = 0 <0.000001>']
    change_trace(root, case, mutate)


def add_linker_sample(root, case, *, alias):
    summary, row = case_row(root, case)
    manifest = parse((root / "candidate-linux.json").read_bytes())
    row["rss"]["processes"].append({
        "pid": 2147000000, "image": verifier.fixed_linker_paths(manifest)[alias],
        "samples": 1, "peak_kib": 1,
    })
    write_json(root / "summary.json", summary)


def change_nodes_elf(root, *, changed_size):
    digest = "1" * 64
    edit_success(root, "nodes", lambda success: success.update(exe_sha256=digest))
    summary, hit = case_row(root, "exact-4096-nodes-hit")
    miss = next(row for row in summary["records"] if row["case"] == "exact-4096-nodes")
    key = miss["publication"]["identity_sha256"]
    entry = f"{verifier.DOMAIN}/{key}"
    new_success = verifier.decode_gz_b64((root / "nodes.success.json.gz.b64").read_bytes(),
                                          "nodes success")[:-1]
    for row in (miss, hit):
        row["publication"]["sha256"] = digest
    hit["publication"]["gzip_base64_bytes"] += changed_size
    for row in summary["records"]:
        for side in ("before", "after"):
            state = row[side]
            if f"{entry}/artifact" in state["cache"]:
                state["cache"][f"{entry}/artifact"]["sha256"] = digest
                state["cache"][f"{entry}/success.json"].update(bytes=len(new_success), sha256=sha(new_success))
            if state["exe"] and state["exe"]["identity_sha256"] == key:
                state["exe"]["sha256"] = digest
    write_json(root / "summary.json", summary)


def insert_extra_core_read(root, case):
    def mutate(lines, row, summary):
        needle = next(line for line in lines if leaf_read(line, row, summary))
        pid, stamp, _call = needle.split(" ", 2)
        epoch, ns = divmod(row["epoch_end_ns"] - 1_000_000, 10**9)
        path = f'{summary["run_dir"]}/link-root/g-leaf.o'
        return lines + [f'{pid} {epoch}.{ns // 1000:06d} read(5<{path}>, ""..., 65536) = 448 <0.000001>']
    change_trace(root, case, mutate)


def remove_linker_exec(root):
    def mutate(lines, row, summary):
        index = next(i for i, line in enumerate(lines) if linker_exec(line, row, summary))
        return lines[:index] + lines[index + 1:]
    change_trace(root, "exact-4096-nodes", mutate)


def tests():
    summary = lambda fields, value: lambda root: change_summary(root, fields, value)
    artifact = lambda name, edit: lambda root: change_artifact(root, name, edit)
    yield "old schema version", summary(("schema_version",), 1), "schema, batch"
    yield "numeric completion", summary(("complete",), 1), "value types differ"
    yield "wrong checkout path", summary(("checkout_path",), "/root/untrusted"), "raw trusted checkout path"
    yield "wrong branch", summary(("branch",), "main"), "schema, batch"
    yield "wrong WSL family", summary(("platform_family",), "windows"), "WSL environment"
    yield "unexpected field", summary(("unbound",), True), "summary fields"
    yield "raw includes published artifact", summary(("artifacts", "validation.json"), "0" * 64), "artifact index"
    yield "artifact hash differs", summary(("artifacts", "cargo.log"), "0" * 64), "indexed digest differs"
    yield "extra archived log", lambda root: (root / "unbound.log").write_bytes(b"extra\n"), "receipt file set"
    yield "nested entry", lambda root: (root / "subdirectory").mkdir(), "non-file entry"
    yield "duplicate JSON key", lambda root: (root / "summary.json").write_bytes(b'{"head":1,"head":2}\n'), "duplicate JSON key"
    yield "CRLF evidence", artifact("cargo.log", lambda data: data.replace(b"\n", b"\r\n")), "line endings"
    yield "missing final LF", artifact("cargo.log", lambda data: data.rstrip(b"\n")), "missing final LF"
    yield "invalid UTF-8", artifact("cargo.log", lambda data: data + b"\xff\n"), "utf-8"
    yield "per-file byte cap", artifact("cargo.log", lambda _data: b"x" * (1024**2 - 1) + b"\n"), "smaller than 1 MiB"
    yield "aggregate byte cap", artifact("cargo.log", lambda data: data + b"x" * 370_000 + b"\n"), "total less than 1 MiB"
    yield "preload trust", artifact("request-id.ts", lambda data: data + b"// edit\n"), "trusted checkout"
    yield "candidate manifest", artifact("candidate-linux.json",
          lambda data: data.replace(b"/link-root", b"/other")), "candidate manifest bytes"
    yield "source archive hash", summary(("archive", "sha256"), "1" * 64), "Git archive"
    yield "shared target", summary(("prepare", "build", "reused_target"), True), "candidate build target"
    yield "stage copy digest", summary(("prepare", "strace", "files", 0, "sha256"), "1" * 64), "fixed strace staged bytes"
    yield "core after capture", summary(("core_after", "bytes"), 1), "post-capture candidate"
    yield "known core digest with wrong size", wrong_measured_core_size, "known candidate core size and manifest"
    yield "no Cargo completion", artifact("cargo.log", lambda data: b"".join(
        line for line in data.splitlines(keepends=True) if b"Finished " not in line)), "Cargo completion"
    yield "fixed Runtime byte count", summary(("fixed_materials", 15, "bytes"), 1), "fixed material"
    yield "warmup linker timing", summary(("warmup", "linker", "elapsed_ns"), 61 * 10**9), "warmup record"
    yield "CLI archive digest", summary(("cli_archive", "sha256"), "1" * 64), "canonical CLI snapshot"
    yield "CLI dependency path", summary(("cli_dependencies", "string-width", "origin"), "elsewhere"), "CLI dependency record"
    yield "source hash", summary(("source_sha256",), "0" * 64), "Xiao source"
    yield "leaf prefix changed", artifact("leaf-prefix.o.b64", change_padding_prefix), "fixed clang leaf prefix"
    yield "fixture source changed", summary(("fixture_source", "prefix_sha256"), "0" * 64), "fixture source"
    yield "fixture archive canonical", lambda root: edit_fixture_scripts(
        root, lambda docs: docs.update(nodes=docs["nodes"].replace("INPUT", " GROUP"))), "fixture script archive contents"
    yield "leaf compile elapsed", summary(("leaf_compile", "elapsed_ns"), 61 * 10**9), "leaf compile elapsed"
    yield "nodes identity dropped reference", lambda root: edit_identity(
        root, "nodes", lambda obj: obj["runtime_link_inputs"]["archives"][0]["references"].pop()), "nodes full identity"
    yield "depth identity truncated chain", lambda root: edit_identity(
        root, "depth", lambda obj: obj["runtime_link_inputs"]["archives"][0]["references"].__setitem__(
            1, obj["runtime_link_inputs"]["archives"][0]["references"][1]["references"][0])), "depth full identity"
    yield "tokens identity extra reference", lambda root: edit_identity(
        root, "tokens", lambda obj: obj["runtime_link_inputs"]["archives"][0]["references"].append(
            obj["runtime_link_inputs"]["archives"][0]["references"][-1])), "tokens full identity"
    yield "baseline identity core", lambda root: edit_identity(
        root, "baseline", lambda obj: obj.update(core_sha256="0" * 64)), "baseline full identity"
    yield "identity archive bytes", summary(("identity_records", "nodes.identity.json.gz.b64", "bytes"), 1), "identity archive metadata"
    yield "success record domain", lambda root: edit_success(
        root, "baseline", lambda obj: obj.update(domain="other")), "success cache record differs"
    yield "success archive gzip mtime", artifact("baseline.success.json.gz.b64",
          lambda data: base64.b64encode(gzip.compress(gzip.decompress(base64.b64decode(data)),
                                                      compresslevel=9, mtime=1)) + b"\n"), "noncanonical gzip encoding"
    yield "witness nodes count", lambda root: change_summary(root, ("witness", "exact-4096-nodes", "graph_nodes"), 4095), "witness"
    yield "case spec tokens", lambda root: change_summary(root, ("case_specs", "exact-16384-tokens", "root_tokens"), 1), "case specification"
    yield "fixture row sha", lambda root: change_fixture(root, "exact-4096-nodes", 2,
          lambda item, _i: item | {"sha256": "0" * 64}), "fixture metadata"
    yield "fixture row mode", lambda root: change_fixture(root, "exact-4096-nodes", 0,
          lambda item, _i: item | {"mode": 0o644}), "fixture metadata"
    yield "fixture row allocated", lambda root: change_fixture(root, "exact-4096-nodes", 2,
          lambda item, _i: item | {"allocated_bytes": 1}), "fixture metadata"
    yield "fixture row mtime", lambda root: change_fixture(root, "exact-4096-nodes", 0,
          lambda item, _i: item | {"mtime_ns": 1}), "fixture mtime"
    yield "wrong flags", summary(("records", 3, "argv", 9), "-fla"), "launch"
    yield "wrong core request", summary(("records", 2, "request_id"), "other"), "request ID"
    yield "tracer alias stderr differs", artifact("exact-4096-nodes.stderr.log",
          lambda data: data.replace(b"into", b"into alias")), "CLI streams differ"
    yield "RSS underreported", summary(("records", 2, "rss", "tree_peak_kib"), 1), "sampled tree RSS"
    yield "RSS PID sample bound", summary(("records", 2, "rss", "processes", 0, "samples"), 50_000), "RSS process samples"
    yield "CLI time beyond timeout", summary(("records", 2, "elapsed_ns"), 381 * 10**9), "CLI elapsed time"
    yield "old ELF mtime drift", summary(("records", 10, "after", "exe", "mtime_ns"), 1), "old ELF, identity, cache and residue protection"
    yield "IR residue", summary(("records", 10, "after", "residue"), ["leaked.bc"]), "snapshot residue"
    yield "cleanup path", summary(("cleanup", "paths", "fixture_runtime", "removed"), False), "cleanup summary"
    yield "changed not_run", summary(("not_run", "windows_macos_cli"), "covered"), "not_run"
    yield "limits changed", summary(("limits", "script_tokens"), 1), "resource limits"
    yield "measurement changed", summary(("measurement", "bytes"), "changed"), "measurement"
    yield "budget policy changed", summary(("budget_policy",), "other"), "build budget policy"
    # Cache window and tree checks.
    yield "nodes namespace retains baseline mtime", lambda root: change_namespace_mtime(
        root, "nodes", lambda miss: miss["before"]["cache"][verifier.DOMAIN]["mtime_ns"]), "cache namespace mtime outside creating miss window"
    for boundary, offset, expected in (
        ("start", -1, "cache namespace mtime outside creating miss window"),
        ("start", 0, None),
        ("end", 0, None),
        ("end", 1, "cache namespace mtime outside creating miss window"),
    ):
        yield f"tokens namespace at miss {boundary} {offset:+d} ns", (
            lambda root, boundary=boundary, offset=offset: change_namespace_mtime(
                root, "tokens", lambda miss: miss[f"epoch_{boundary}_ns"] + offset)), expected
    yield "cache namespace recorded as file", lambda root: forge_cache_tree(root, "namespace"), "cache directory fields"
    yield "cache entry recorded as file", lambda root: forge_cache_tree(root, "entry"), "cache directory fields"
    yield "cache artifact with a child", lambda root: forge_cache_tree(root, "artifact"), "cache path set"
    yield "nodes artifact before miss window", lambda root: change_cache_entry_mtime(
        root, "nodes", lambda meta, row, _s: meta | {"mtime_ns": next(
            item for item in _s["records"] if item["case"] == "exact-4096-nodes")["epoch_start_ns"] - 1}), "cache mtime outside case window"
    yield "nodes success mtime after miss", lambda root: change_cache_entry_mtime(
        root, "nodes", lambda meta, row, _s: meta | {"mtime_ns": next(
            item for item in _s["records"] if item["case"] == "exact-4096-nodes")["epoch_end_ns"] + 1}, artifact=False), "cache mtime outside case window"
    yield "nodes entry dir mtime before miss", lambda root: change_identity_mtime(
        root, "nodes", lambda meta, miss: meta | {"mtime_ns": miss["epoch_start_ns"] - 1}), "cache entry directory mtime outside creating miss window"
    # Trace checks.
    yield "not canonical gzip", wrong_trace_encoding, "not canonical gzip"
    yield "trace metadata lines", lambda root: change_summary(
        root, ("records", 2, "trace", "lines"), 1), "trace metadata"
    yield "trace event outside window", trace_line("exact-4096-nodes", leaf_read,
          lambda line: [re.sub(r" [0-9]+\.[0-9]{6} ", " 9999999999.000000 ", line, count=1)]), "trace event outside"
    yield "leaf read loses one byte", trace_line("exact-4096-nodes", leaf_read,
          lambda line: [line.replace(" = 448 <", " = 447 <")]), "core read differs"
    yield "leaf EOF asks two bytes", trace_line("exact-4096-nodes", leaf_eof,
          lambda line: [line.replace(", 65536) = 0 <", ", 2) = 0 <")]), "core read differs"
    yield "leaf read wrong path", trace_line("exact-4096-nodes", leaf_read,
          lambda line: [line.replace("/g-leaf.o>", "/libc.so>")]), "core read differs"
    yield "leaf read missing", trace_line("exact-4096-nodes", leaf_read,
          lambda line: []), "core read count differs"
    yield "core digest request differs", trace_line("exact-16384-tokens", core_digest_line,
          lambda line: [re.sub(r", [0-9]+\)", ", 1)", line, count=1)]), "core read differs"
    yield "non-core read wrong fixture", trace_line("exact-4096-nodes", noncore_read,
          lambda line: [line.replace("/usr/lib/x86_64-linux-gnu/Scrt1.o", "/usr/lib/x86_64-linux-gnu/crtn.o")]), "unexpected non-core read event"
    yield "miss linker exec missing", remove_linker_exec, "fixed linker execve differs"
    yield "hit invokes linker", lambda root: insert_hit_linker(root, "exact-32-depth-hit"), "cache hit invoked the linker"
    yield "untraced hit samples fixed linker alias", lambda root: add_linker_sample(
        root, "exact-4096-nodes-hit", alias=True), "exact-4096-nodes-hit: unexpected fixed linker RSS samples"
    yield "rejection samples filtered fixed linker", lambda root: add_linker_sample(
        root, "over-depth-33", alias=False), "over-depth-33: unexpected fixed linker RSS samples"
    yield "miss samples a second fixed linker PID", lambda root: add_linker_sample(
        root, "exact-4096-nodes", alias=True), "exact-4096-nodes: unexpected fixed linker RSS samples"
    yield "over extra leaf read", lambda root: insert_extra_core_read(root, "over-nodes-4097"), "core read count differs"
    yield "over-tokens root read changed", trace_line("over-tokens-16385",
          lambda line, row, _s: sampled(line, row) and " read(" in line and "graph-runtime.a>" in line and '""...' in line,
          lambda line: [re.sub(r", [0-9]+\)", ", 1)", line, count=1)]), "core read differs"
    yield "over-nodes missing crtn rejection", trace_line("over-nodes-4097",
          lambda line, row, _s: sampled(line, row) and " read(" in line and "crtendS.o>" in line,
          lambda line: []), "core read count differs"
    yield "trace path outside filters", trace_line("exact-4096-nodes", leaf_read,
          lambda line: [line.replace("/g-leaf.o>", "/outside.bin>")]), "does not refer to a filtered path"


def core_checks():
    yield "success cache hit mismatch", lambda root: change_stdout(
        root, "exact-4096-nodes-hit", lambda data: data.replace(b'\\"cache_hit\\":true', b'\\"cache_hit\\":false')), "publish JSON"
    yield "over refusal code", lambda root: change_stdout(
        root, "over-depth-33", lambda data: data.replace(b"X11-CLI-OBF-003", b"X11-CLI-OBF-007")), "refusal JSON"
    yield "over refusal stage", lambda root: change_stdout(
        root, "over-tokens-16385", lambda data: data.replace(b"link-script-token-budget", b"identity-resource-budget")), "refusal JSON"
    yield "over exit mismatch", lambda root: change_stdout(
        root, "over-nodes-4097", lambda data: data.replace(b'"exit_code":2', b'"exit_code":1')), "refusal JSON"
    yield "publication token identity", lambda root: change_stdout(
        root, "exact-4096-nodes", lambda data: re.sub(
            rb'identity_sha256\\":\\"[0-9a-f]{64}', b'identity_sha256\\":\\"' + b"0" * 64, data, count=1)), "publish JSON"
    yield "publication gzip size", lambda root: change_summary(
        root, ("records", 2, "publication", "gzip_base64_bytes"), 1), "publication token differs"
    yield "known ELF with wrong gzip size", lambda root: change_summary(
        root, ("records", 2, "publication", "gzip_base64_bytes"), 2889989), "gzip+base64 size for the same SHA-256"
    yield "new ELF with consistent gzip size", lambda root: change_nodes_elf(root, changed_size=0), None
    yield "new ELF with inconsistent hit gzip size", lambda root: change_nodes_elf(
        root, changed_size=4), "exact-4096-nodes-hit: ELF length and gzip+base64 size for the same SHA-256"
    yield "publication ELF bytes", lambda root: change_summary(
        root, ("records", 2, "publication", "bytes"), 1), "stable ELF identity"
    yield "over after exe changed", lambda root: change_row_snapshot(
        root, "over-tokens-16385", "after", lambda state, _s: state | {"exe": state["exe"] | {"mtime_ns": state["exe"]["mtime_ns"] + 1}}), "old ELF, identity, cache and residue protection"
    yield "state chain", lambda root: change_row_snapshot(
        root, "exact-4096-nodes", "before", lambda state, _s: state | {"exe": state["exe"] | {"mtime_ns": state["exe"]["mtime_ns"] + 1}}), "publication state chain"
    yield "hit exe not republished", change_hit_publish_time, "published EXE mtime outside window"
    yield "row code stage mismatch", lambda root: change_summary(
        root, ("records", 10, "stage"), "identity-resource-budget"), "rejection diagnosis differs"
    yield "run output differs", lambda root: change_artifact(
        root, "baseline-miss.run.stdout.log", lambda data: b"2\n"), "ELF runtime output"
    yield "over witness attempted_nodes", lambda root: change_summary(
        root, ("records", 8, "witness", "attempted_nodes"), 4096), "witness"


def expect_failure(action, diagnosis):
    try:
        action()
    except (OSError, ValueError) as error:
        require(diagnosis in str(error), f"wanted {diagnosis!r}, got {error}")
    else:
        raise ValueError(f"verification accepted regression: {diagnosis}")


def owned_run():
    run = Path(f"/root/xiao-r8-exact-graph-{uuid4().hex[:8]}")
    run.mkdir(mode=0o700)
    (run / prepare.MARKER).write_bytes(f"{BATCH}\n{run}\n".encode())
    return run


def wsl_cleanup(root, summary):
    run = owned_run()
    try:
        (run / prepare.MARKER).write_bytes(b"wrong owner marker\n")
        expect_failure(lambda: prepare.clean_run(run), "invalid run marker")
        require(run.is_dir(), "cleanup removed a run with the wrong marker")
    finally:
        (run / prepare.MARKER).write_bytes(f"{BATCH}\n{run}\n".encode())
        prepare.clean_run(run)

    run = owned_run()
    occupied = root / "occupied"
    occupied.mkdir()
    marker = occupied / "keep"
    marker.write_bytes(b"other caller\n")
    expect_failure(lambda: probe.common.run_probe(run, occupied), "exist and be empty")
    require(not run.exists() and list(occupied.iterdir()) == [marker]
            and marker.read_bytes() == b"other caller\n", "nonempty receipt cleanup or protection differs")

    run = owned_run()
    empty = root / "empty"
    empty.mkdir()
    original = probe.common.capture

    def interrupted(*_args):
        raise ValueError("injected capture failure")

    try:
        probe.common.capture = interrupted
        expect_failure(lambda: probe.common.run_probe(run, empty), "injected capture failure")
        require(not run.exists() and {file.name for file in empty.iterdir()} == {"cleanup.json"}
                and parse((empty / "cleanup.json").read_bytes()) == prepare.cleanup_record(run),
                "failed capture cleanup receipt differs")
    finally:
        probe.common.capture = original
        if run.exists():
            prepare.clean_run(run)

    parallel = owned_run()
    try:
        require(verifier.checks.check_live(summary, False)["status"] == "ok" and parallel.is_dir(),
                "live verification touches another active run")
    finally:
        prepare.clean_run(parallel)
    return 4


def wsl_repro_import():
    commands = (HERE / "commands.md").read_text(encoding="utf-8")
    section = commands.partition("### 固定检出与证据导入\n")[2]
    bootstrap = section.partition("```bash\n")[2].partition("\n```")[0]
    require(bootstrap, "documented checkout and import commands missing")
    require(f"source_head={HEAD}" in bootstrap, "documented pinned source HEAD missing")
    package = "ansi-regex"
    origin = f"node_modules/.bun/{package}@{probe.CLI_PACKAGES[package]}/node_modules/{package}"
    script = bootstrap + f'\nmv -- "{origin}" "$scratch/missing-dependency"\npython3 -B "$assets/verify.py"\n'
    result = subprocess.run(["bash", "-c", script, "r8-graph-repro"], cwd=REPO,
                            capture_output=True, text=True, encoding="utf-8", timeout=300)
    require(result.stdout,
            f"documented checkout and import failed: {result.stdout}{result.stderr}")
    published = parse(result.stdout)
    require(published["status"] == "ok" and published["live"] == {
        "status": "ok", "fixed_materials_hashed": 21, "native_origins_hashed": 7,
        "cli_dependency_trees_hashed": len(probe.CLI_PACKAGES), "run_removed": True,
    }, f"documented checkout and import did not check live files: {published}")
    require(result.returncode == 1 and f"{origin}/package.json" in result.stderr,
            f"live verification did not reject the missing Bun tree: {result.stdout}{result.stderr}")
    return 2


def checkout_cases(parent, published):
    checkout = parent / "checkout"
    prepare.git("clone", "--quiet", "--shared", "--no-checkout", "-c", "core.autocrlf=false",
                "--", str(REPO), str(checkout))
    prepare.git("switch", "--quiet", "--detach", "9e13b6979b004c6246f42be97a1e315bde43c421", repo=checkout)
    assets = checkout / verifier.ASSET
    for name, data in published.items():
        (assets / name).write_bytes(data)
    argv = [sys.executable, "-B", str(assets / "verify.py"), "--skip-git-status", "--offline-only"]
    result = subprocess.run(argv, cwd=checkout, capture_output=True, timeout=180)
    require(result.returncode == 0 and parse(result.stdout)["status"] == "ok",
            f"publication verification at evidence HEAD failed: {result.stderr!r}")

    raw = parent / "isolated-raw"
    raw.mkdir()
    # Load the fixture builder from this checkout so it resolves its own WSL path.
    build_fixture = (
        "import runpy, sys; from pathlib import Path; "
        "script, output = map(Path, sys.argv[1:]); sys.path.insert(0, str(script.parent)); "
        "fixture = runpy.run_path(str(script)); "
        "files = fixture['verifier_raw_archive'](fixture['verifier'].checks.read_receipt(script.parent)); "
        "[(output / name).write_bytes(data) for name, data in files.items()]"
    )
    subprocess.run([sys.executable, "-B", "-c", build_fixture, str(assets / Path(__file__).name), str(raw)],
                   cwd=checkout, capture_output=True, check=True, timeout=180)
    result = subprocess.run([*argv, "--raw-capture", "--receipt", str(raw)],
                            cwd=checkout, capture_output=True, timeout=180)
    require(result.returncode == 0 and parse(result.stdout)["status"] == "ok",
            f"raw verification at relocated evidence checkout failed: {result.stderr!r}")

    # Move only the temporary HEAD so the negative case fails at commit comparison.
    prepare.git("update-ref", "--no-deref", "HEAD", "2e620d96eda67ad84ffadf9f42f412ade4ad9a1c", repo=checkout)
    result = subprocess.run(argv, cwd=checkout, capture_output=True, timeout=180)
    require(result.returncode == 1 and b"checkout HEAD production inputs" in result.stderr,
            f"publication verification did not reject changed source HEAD: {result.stderr!r}")
    return 3


def main():
    require(__debug__, "regressions require Python without optimization")
    published = verifier.checks.read_receipt(HERE)
    raw = verifier_raw_archive(published)
    count = 0
    with tempfile.TemporaryDirectory(prefix="xiao-r8-exact-graph-regressions-") as temp:
        parent = Path(temp).resolve()
        root = parent / "receipt"
        root.mkdir()

        def install(files):
            for path in root.iterdir():
                path.rmdir() if path.is_dir() else path.unlink()
            for name, data in files.items():
                (root / name).write_bytes(data)

        def verify(raw_mode):
            return verifier.verify_receipt(root, raw=raw_mode, offline=True, skip_status=True)

        def accept(raw_mode):
            nonlocal count
            require(verify(raw_mode)["status"] == "ok", "positive control failed")
            count += 1

        def reject(raw_mode, diagnosis):
            nonlocal count
            expect_failure(lambda: verify(raw_mode), diagnosis)
            count += 1

        install(published)
        accept(False)
        reject(True, "summary fields")
        change_artifact(root, "README.md", lambda data: data + b"untrusted changes\n")
        reject(False, "trusted checkout")
        install(published)
        change_summary(root, ("python",), "3.99.99")
        reject(False, "trusted published capture digest")
        install(published)
        change_artifact(root, "validation.json", lambda data: data.replace(b'"exit": 0', b'"exit": 2', 1))
        reject(False, "gate")
        install(published)
        change_artifact(root, "validation.json", lambda data: data.replace(b'"?? .codex-tmp/"', b'"?? other/"', 1))
        reject(False, "gate status")
        install(published)
        change_summary(root, ("graph_lookups_per_pass",), {
            "exact-4096-nodes": 4118, "exact-32-depth": 67, "exact-16384-tokens": 4116,
        })
        reject(False, "graph lookups per pass")
        install(published)
        undercounted = {name: count - 1 for name, count in verifier.REGRESSION_TESTS.items()}
        change_summary(root, ("regression_tests",), undercounted)
        change_artifact(root, "validation.json",
                        lambda data: prepare.json_bytes(parse(data) | {"regression_tests": undercounted}))
        reject(False, "summary regression test counts")
        install(raw)
        accept(True)
        reject(False, "summary fields")
        optimized = subprocess.run([sys.executable, "-B", "-O", str(HERE / "verify.py")],
                                   check=False, capture_output=True, timeout=45)
        require(optimized.returncode == 1 and b"requires Python without optimization" in optimized.stderr,
                "optimized verifier was not rejected")
        count += 1
        for label, mutate, diagnosis in (*tests(), *core_checks()):
            install(raw)
            mutate(root)
            try:
                if diagnosis is None:
                    accept(True)
                else:
                    reject(True, diagnosis)
            except ValueError as error:
                raise ValueError(f"{label}: {error}") from error
        count += checkout_cases(parent, published)
        platform_key = "windows"
        if sys.platform == "linux" and "microsoft" in platform.release().lower():
            count += wsl_repro_import()
            count += wsl_cleanup(parent, parse(raw["summary.json"]))
            platform_key = "wsl"
        require(count == verifier.REGRESSION_TESTS[platform_key], f"executed {count} regression tests")
    require(not parent.exists(), "regression temporary directory remains")
    print(prepare.json_bytes({"status": "ok", "tests": count, "temporary_removed": True}).decode(), end="")


def verifier_raw_archive(published):
    body = parse(published["summary.json"])
    for name in verifier.PUBLICATION_FIELDS:
        body.pop(name)
    body["artifacts"].pop("validation.json")
    body["supporting_artifacts"] = {key: body["supporting_artifacts"][key] for key in verifier.SUPPORT}
    body["checkout_path"] = verifier.checks.checkout_wsl_path()
    raw = {name: published[name] for name in body["artifacts"] | body["supporting_artifacts"]}
    return raw | {"summary.json": canonical(body) + b"\n"}


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"verify-regressions: {error}")
