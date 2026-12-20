"""Exercise receipt binding, exact path reads and cleanup using disposable copies."""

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
MISS, HIT, FLA = probe.TRACED


def write_json(path, value):
    path.write_bytes(prepare.json_bytes(value))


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


def trace_line(case, selector, edit):
    def mutate(lines, row, summary):
        needle = next(index for index, line in enumerate(lines) if selector(line, row, summary))
        lines[needle:needle + 1] = edit(lines[needle])
        return lines

    return lambda root: change_trace(root, case, mutate)


def sampled(line, row):
    return int(line.split(" ", 1)[0]) in row["rss"]["core_tids"]


def padding_read(line, row, _summary):
    return sampled(line, row) and " read(" in line and f"/{probe.PADDING}>" in line and " = 65536 <" in line


def quota_eof(line, row, _summary):
    return sampled(line, row) and " read(" in line and '/crtn.o>, "", 1) = 0 <' in line


def runtime_fingerprint(line, row, _summary):
    return sampled(line, row) and ' read(' in line and '/exact-runtime.a>, ""..., 36) = 36 <' in line


def fla_size(line, row, _summary):
    return sampled(line, row) and " statx(" in line and '/fla-over.o", AT_STATX_SYNC_AS_STAT,' in line


def missing_size_mask(line):
    return [re.sub(r"stx_mask=[^,]+", "stx_mask=STATX_TYPE", line)]


def wrong_trace_encoding(root):
    name = f"{MISS}.trace.gz.b64"

    def edit(data):
        raw = gzip.decompress(base64.b64decode(data))
        return base64.b64encode(gzip.compress(raw, compresslevel=9, mtime=1)) + b"\n"

    change_artifact(root, name, edit)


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


def insert_fla_open(lines, row, summary):
    line = next(line for line in reversed(lines) if fla_size(line, row, summary))
    pid, _stamp, _call = line.split(" ", 2)
    epoch, ns = divmod(row["epoch_end_ns"] - 1_000_000, 10**9)
    stamp = f"{epoch}.{ns // 1000:06d}"
    path = f'{summary["run_dir"]}/cli/fla-over.o'
    return lines + [f'{pid} {stamp} openat(AT_FDCWD, "{path}", O_RDONLY|O_CLOEXEC) = 5<{path}> <0.000001>']


def insert_hit_linker(lines, row, _summary, *, alias=False):
    linker = row["launched_argv"][row["launched_argv"].index("-P") + 3]
    if alias:
        linker = linker.rsplit("/", 1)[0] + "/lld"
    epoch, ns = divmod(row["epoch_end_ns"] - 1_000_000, 10**9)
    return lines + [f'2147000000 {epoch}.{ns // 1000:06d} execve("{linker}", [...], 0x88 /* 2 vars */) = 0 <0.000001>']


def linker_on_unobserved_pid(lines, row, _summary):
    linker = next(process for process in row["rss"]["processes"] if process["image"].endswith("/bin/lld"))
    prefix = f"{linker['pid']} "
    require(any(line.startswith(prefix) and " execve(" in line for line in lines), "missing linker execve")
    return ["2147000000 " + line[len(prefix):] if line.startswith(prefix) else line for line in lines]


def change_exact_cache_artifact(root, edit):
    path = root / "summary.json"
    summary = parse(path.read_bytes())
    key = f'{probe.common.DOMAIN}/{summary["records"][2]["publication"]["identity_sha256"]}/artifact'
    for row in summary["records"]:
        for side in ("before", "after"):
            cache = row[side]["cache"]
            if key in cache:
                cache[key] = edit(cache[key], summary)
    write_json(path, summary)


def forge_cache_tree(root, node):
    path = root / "summary.json"
    summary = parse(path.read_bytes())
    namespace = probe.common.DOMAIN
    entry = f'{namespace}/{summary["records"][2]["publication"]["identity_sha256"]}'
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


def review34_tests():
    yield "C97 exact cache mtime before creating miss", lambda root: change_exact_cache_artifact(
        root, lambda record, summary: record | {"mtime_ns": summary["records"][2]["epoch_start_ns"] - 10**9}
    ), "cache mtime outside case window"
    yield "C97 exact cache mtime at creating miss start", lambda root: change_exact_cache_artifact(
        root, lambda record, summary: record | {"mtime_ns": summary["records"][2]["epoch_start_ns"]}
    ), None
    yield "C102 cache namespace recorded as file", lambda root: forge_cache_tree(root, "namespace"), "cache directory fields"
    yield "C102 cache entry recorded as file", lambda root: forge_cache_tree(root, "entry"), "cache directory fields"
    yield "C102 cache artifact with a child", lambda root: forge_cache_tree(root, "artifact"), "cache path set"


def change_exact_namespace_mtime(root, select_mtime):
    path = root / "summary.json"
    summary = parse(path.read_bytes())
    rows = summary["records"]
    miss = next(row for row in rows if row["case"] == MISS)
    mtime = select_mtime(miss)
    miss["after"]["cache"][probe.common.DOMAIN]["mtime_ns"] = mtime
    for row in rows[rows.index(miss) + 1:]:
        for side in ("before", "after"):
            row[side]["cache"][probe.common.DOMAIN]["mtime_ns"] = mtime
    write_json(path, summary)


def review35_tests():
    diagnosis = "cache namespace mtime outside creating miss window"
    yield "C104 exact namespace retains baseline mtime", lambda root: change_exact_namespace_mtime(
        root, lambda miss: miss["before"]["cache"][probe.common.DOMAIN]["mtime_ns"]
    ), diagnosis
    for boundary, offset, expected in (
        ("start", -1, diagnosis), ("start", 0, None), ("end", 0, None), ("end", 1, diagnosis),
    ):
        yield f"C104 exact namespace at miss {boundary} {offset:+d} ns", (
            lambda root, boundary=boundary, offset=offset: change_exact_namespace_mtime(
                root, lambda miss: miss[f"epoch_{boundary}_ns"] + offset)
        ), expected


def core_statx(line, _row, summary):
    return " statx(AT_FDCWD" in line and f'"{summary["prepare"]["build"]["core"]["path"]}",' in line


def padding_statx(line, row, _summary):
    return sampled(line, row) and " statx(AT_FDCWD" in line and f'/{probe.PADDING}", AT_STATX_SYNC_AS_STAT,' in line


def padding_fd_statx(line, row, _summary):
    return (sampled(line, row) and " statx(" in line and f"/{probe.PADDING}>" in line
            and "AT_EMPTY_PATH" in line)


def move_runtime_statx_into_inventory(lines, row, _summary):
    metadata = next(index for index, line in enumerate(lines) if sampled(line, row)
                    and " statx(AT_FDCWD" in line and '/exact-runtime.a", AT_STATX_SYNC_AS_STAT,' in line)
    call = lines.pop(metadata)
    closing = max(index for index, line in enumerate(lines[:metadata])
                  if sampled(line, row) and " close(" in line and f"/{probe.PADDING}>" in line)
    pid, stamp, call_text = call.split(" ", 2)
    prior = lines[closing - 1].split()
    previous_end = (verifier.checks.trace_time_ns(prior[1])
                    + verifier.checks.trace_time_ns(prior[-1][1:-1]))
    close_start = verifier.checks.trace_time_ns(lines[closing].split()[1])
    duration = verifier.checks.trace_time_ns(call.split()[-1][1:-1])
    require(prior[0] == pid and previous_end + 1_000 + duration <= close_start,
            "no nonoverlapping window before the inventory padding close")
    seconds, nanos = divmod(previous_end + 1_000, 10**9)
    lines.insert(closing, f"{pid} {seconds}.{nanos // 1_000:06d} {call_text}")
    return lines


def change_rustc_details(root, change):
    summary = parse((root / "summary.json").read_bytes())
    fields = ("prepare", "build", "version_probes", "rustc", "stdout")
    stdout = summary["prepare"]["build"]["version_probes"]["rustc"]["stdout"]
    modified = change(stdout)
    require(modified != stdout, "rustc details mutation did not take effect")
    change_summary(root, fields, modified)


def change_exact_compressed_size(root, *, both=False):
    path = root / "summary.json"
    summary = parse(path.read_bytes())
    for row in summary["records"][2 if both else 3:4]:
        row["publication"]["gzip_base64_bytes"] += 4
    write_json(path, summary)


def review33_tests():
    yield "C95 detached capture checkout", lambda root: change_summary(root, ("branch",), ""), "schema, batch, checkout and completion"
    yield "C96 hit invokes resolved linker", lambda root: change_trace(
        root, HIT, lambda lines, row, summary: insert_hit_linker(lines, row, summary, alias=True)), "cache hit unexpectedly"
    yield "C96 miss linker PID not sampled", lambda root: change_trace(root, MISS, linker_on_unobserved_pid), "fixed linker execution was not sampled"
    yield "C97 cached ELF recorded as directory", lambda root: change_exact_cache_artifact(
        root, lambda record, _: {name: record[name] for name in ("mode", "mtime_ns")}), "cache artifact regular-file fields"
    yield "C97 cached ELF mtime after last case", lambda root: change_exact_cache_artifact(
        root, lambda record, summary: record | {"mtime_ns": summary["records"][-1]["epoch_end_ns"] + 1000 * 10**9}), "cache mtime outside case window"
    yield "C98 candidate core length in FLA trace", trace_line(FLA, core_statx,
          lambda line: [re.sub(r"stx_size=[0-9]+", "stx_size=1", line, count=1)]), "statx size"
    yield "C98 candidate core metadata nofollow", trace_line(FLA, core_statx,
          lambda line: [line.replace(", AT_STATX_SYNC_AS_STAT, ", ", AT_STATX_SYNC_AS_STAT|AT_SYMLINK_NOFOLLOW, ")]), "candidate core following statx"
    yield "C98 candidate core mask lacks size", trace_line(FLA, core_statx, missing_size_mask), "STATX_TYPE and STATX_SIZE"
    yield "C99 prepared rustc commit", lambda root: change_rustc_details(
        root, lambda value: re.sub(r"(?m)^commit-hash: [0-9a-f]+$", "commit-hash: deadbeef0", value)), "fixed rustc -vV output"
    yield "C99 prepared rustc host", lambda root: change_rustc_details(
        root, lambda value: value.replace("host: x86_64-", "host: aarch64-")), "prepared rustc host"
    yield "C99 prepared rustc banner disagrees with warmup", lambda root: change_rustc_details(
        root, lambda value: value.replace("(ac68faa20 ", "(deadbeef0 ", 1)), "prepared and warmup rustc version"
    yield "C100 stale graph pre-open statx", lambda root: change_trace(root, MISS, move_runtime_statx_into_inventory), "pre-open following statx precedes prior close"
    yield "C100 padding pathname permissions", trace_line(MISS, padding_statx,
          lambda line: [line.replace("stx_mode=S_IFREG|0444", "stx_mode=S_IFREG|0666")]), "fixture statx permissions differ"
    yield "C100 padding descriptor permissions", trace_line(MISS, padding_fd_statx,
          lambda line: [line.replace("stx_mode=S_IFREG|0444", "stx_mode=S_IFREG|0666")]), "fixture statx permissions differ"
    yield "C101 exact hit compression length", change_exact_compressed_size, "ELF length and gzip+base64 size"
    yield "C101 exact miss and hit compression length", lambda root: change_exact_compressed_size(root, both=True), "ELF length and gzip+base64 size"


def tests():
    summary = lambda fields, value: lambda root: change_summary(root, fields, value)
    artifact = lambda name, edit: lambda root: change_artifact(root, name, edit)
    yield "old schema version", summary(("schema_version",), 1), "schema, batch"
    yield "numeric completion", summary(("complete",), 1), "value types differ"
    yield "wrong checkout path", summary(("checkout_path",), "/root/untrusted"), "raw trusted checkout path"
    yield "wrong HEAD", summary(("head",), "0" * 40), "schema, batch"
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
    yield "capture trust", artifact("probe.py", lambda data: data + b"# edit\n"), "trusted checkout"
    yield "candidate manifest", artifact("candidate-linux.json",
          lambda data: data.replace(b"/link-root", b"/other")), "candidate manifest bytes"
    # Each mutation refreshes the altered artifact index before semantic verification.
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
    yield "script byte changed", artifact("fixture-script.ld", lambda data: data.replace(b"INPUT", b"GROUP")), "fixture script bytes"
    yield "compiled padding prefix changed", artifact("padding-prefix.o.b64", change_padding_prefix), "fixed clang padding prefix"
    yield "padding start data offset", summary(("records", 2, "fixtures_before", 2, "first_data"), 4096), "fixture stability"
    yield "wrong exact plan", summary(("budget_plan", "graph_bytes"), prepare.LIMIT - 1), "budget composition"
    yield "wrong exact leaf size", summary(("budget_plan", "graph", 2, "bytes"), prepare.LIMIT), "budget composition"
    yield "exact identity source", artifact("exact.identity.json", lambda data: data.replace(b'"references":[]', b'"references":[0]', 1)), "full exact ELF identity"
    yield "success record encoding", artifact("exact.success.json", lambda data: b" " + data), "exact success cache record"
    yield "wrong flags", summary(("records", 4, "argv", 9), "-sub"), "fla-over launch"
    yield "wrong core request", summary(("records", 2, "request_id"), "other"), "exact-512mib request ID"
    yield "tracer alias stderr differs", artifact(f"{MISS}.stderr.log", lambda data: data.replace(b"into", b"into alias")), "CLI streams differ"
    yield "RSS underreported", summary(("records", 2, "rss", "tree_peak_kib"), 1), "sampled tree RSS"
    yield "RSS PID sample bound", summary(("records", 2, "rss", "processes", 0, "samples"), 50_000), "RSS process samples"
    yield "CLI time beyond timeout", summary(("records", 2, "elapsed_ns"), 381 * 10**9), "CLI elapsed time"
    yield "old ELF mtime drift", summary(("records", 4, "after", "exe", "mtime_ns"), 1), "old ELF"
    yield "IR residue", summary(("records", 4, "after", "residue"), ["leaked.bc"]), "snapshot residue"
    yield "cleanup path", summary(("cleanup", "paths", "fixture_leaf", "removed"), False), "cleanup summary"
    yield "changed not_run", summary(("not_run", "link_script_depth_32"), "covered"), "not_run"
    yield "not canonical gzip", wrong_trace_encoding, "not canonical gzip"
    yield "read return loses one byte", trace_line(MISS, padding_read,
          lambda line: [line.replace(" = 65536 <", " = 65535 <")]), "charged read bytes"
    yield "read on wrong FD", trace_line(MISS, padding_read,
          lambda line: [re.sub(r"read\([0-9]+<", "read(123<", line, count=1)]), "open descriptor"
    yield "fragmented trace", trace_line(MISS, padding_read,
          lambda line: [line + " <unfinished ...>"]), "unrecombined syscall"
    yield "graph EOF asks for two bytes", trace_line(MISS, quota_eof,
          lambda line: [line.replace(', "", 1)', ', "", 2)')]), "one-byte EOF probe"
    yield "graph EOF returns nonzero", trace_line(MISS, quota_eof,
          lambda line: [line.replace(" = 0 <", " = 1 <")]), "charged read bytes"
    yield "read after case end", trace_line(MISS, padding_read,
          lambda line: [re.sub(r" [0-9]+\.[0-9]{6} ", " 9999999999.000000 ", line, count=1)]), "trace event outside"
    yield "unbudgeted extra byte changed", trace_line(MISS, runtime_fingerprint,
          lambda line: [line.replace('..., 36)', '..., 64)')]), "backend Runtime fingerprint"
    yield "wrong mmap byte count", trace_line(MISS, lambda line, *_: " mmap(" in line and "/r8-padding.o>" in line,
          lambda line: [re.sub(r"mmap\(NULL, [0-9]+", "mmap(NULL, 7", line, count=1)]), "padding mmap witness"
    yield "hit invokes fixed linker", lambda root: change_trace(root, HIT, insert_hit_linker), "cache hit unexpectedly"
    yield "fla size changed", trace_line(FLA, fla_size,
          lambda line: [line.replace("stx_size=536870913", "stx_size=536870912")]), "statx size"
    yield "fla size mask absent", trace_line(FLA, fla_size, missing_size_mask), "STATX_TYPE and STATX_SIZE"
    yield "fla opens before rejecting", lambda root: change_trace(root, FLA, insert_fla_open), "over-limit Runtime was opened"


def read_archive():
    return verifier.checks.read_receipt(HERE)


def raw_archive(published):
    body = parse(published["summary.json"])
    body["artifacts"].pop("validation.json")
    body["supporting_artifacts"] = {key: body["supporting_artifacts"][key] for key in verifier.SUPPORT}
    raw = {name: published[name] for name in body["artifacts"] | body["supporting_artifacts"]}
    return raw | {"summary.json": prepare.json_bytes(body)}


def expect_failure(action, diagnosis):
    try:
        action()
    except (OSError, ValueError) as error:
        require(diagnosis in str(error), f"wanted {diagnosis!r}, got {error}")
    else:
        raise ValueError(f"verification accepted regression: {diagnosis}")


def owned_run():
    run = Path(f"/root/xiao-r8-exact512-{uuid4().hex[:8]}")
    run.mkdir(mode=0o700)
    (run / prepare.MARKER).write_bytes(f"{BATCH}\n{run}\n".encode())
    return run


def wsl_repro_import():
    commands = (HERE / "commands.md").read_text(encoding="utf-8")
    section = commands.partition("### 固定检出与证据导入\n")[2]
    bootstrap = section.partition("```bash\n")[2].partition("\n```")[0]
    require(bootstrap, "C95 documented checkout and import commands missing")
    import_command = 'git archive --format=tar "$evidence_head" -- "$assets" | tar -xf -'
    before, separator, after = bootstrap.partition(import_command)
    require(separator, "C95 documented original archive import missing")
    originals_check = r'''
test "$(git rev-parse HEAD)" = "$1"
test "$(git branch --show-current)" = codex/23a-ollvm-probe
test -z "$(git ls-tree -r --name-only HEAD -- "$assets")"
mapfile -t originals < <(git ls-tree -r --name-only "$2" -- "$assets")
test "${#originals[@]}" -eq 44
test "$(find "$assets" -type f | wc -l)" -eq 44
for path in "${originals[@]}"; do
  git show "$2:$path" | cmp -- - "$path"
done
'''
    revised_check = r'''
test "$(find "$assets" -type f | wc -l)" -eq 44
for path in "${originals[@]}"; do
  cmp -- "$repo/$path" "$path"
done
python3 -B - "$assets" <<'PY'
from pathlib import Path
import runpy
import subprocess
import sys
from tempfile import TemporaryDirectory

assets = Path(sys.argv[1]).resolve()
sys.path.insert(0, str(assets))
from framework import prepare
import probe

prepare.check_checkout()
summary = prepare.unique_json((assets / "summary.json").read_bytes())
prepare.require(probe.cli_dependencies() == summary["cli_dependencies"], "copied CLI dependency trees differ")

suite = runpy.run_path(str(assets / "verify-regressions.py"))
raw = suite["raw_archive"](suite["read_archive"]())
body = prepare.unique_json(raw["summary.json"])
body["checkout_path"] = Path.cwd().as_posix()
raw["summary.json"] = prepare.json_bytes(body)
with TemporaryDirectory(prefix="r8-exact512-revised-raw-", dir=Path.cwd().parent) as folder:
    receipt = Path(folder)
    for name, data in raw.items():
        (receipt / name).write_bytes(data)
    command = [sys.executable, "-B", str(assets / "verify.py"), "--receipt", folder, "--raw-capture"]
    good = subprocess.run(command, capture_output=True, timeout=180)
    prepare.require(good.returncode == 0, f"revised raw positive control failed: {good.stderr!r}")
    report = prepare.unique_json(good.stdout)
    prepare.require(report["status"] == report["git_worktree"] == report["live"]["status"] == "ok",
                    "revised raw verification did not pass the live checks")
    _, mutate, diagnosis = next(suite["review34_tests"]())
    mutate(receipt)
    bad = subprocess.run(command, capture_output=True, timeout=180)
    prepare.require(bad.returncode == 1 and not bad.stdout and diagnosis.encode() in bad.stderr,
                    f"revised raw verifier failed to reject the early cache mtime: {bad.stderr!r}")
PY
'''
    script = before + separator + "\n" + originals_check + after + "\n" + revised_check
    result = subprocess.run(["bash", "-c", script, "r8-repro-import", HEAD,
                             "4de1806b2870f535c577c290f3d9fa102e9ac401"],
                            cwd=REPO, capture_output=True, text=True, encoding="utf-8", timeout=300)
    require(result.returncode == 0, f"C95/C103 documented checkout and import failed: {result.stdout}{result.stderr}")
    return 3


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


def main():
    require(__debug__, "regressions require Python without optimization")
    published = read_archive()
    raw = raw_archive(published)
    count = 0
    with tempfile.TemporaryDirectory(prefix="xiao-r8-exact512-regressions-") as temp:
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

        install(published)
        require(verify(False)["status"] == "ok", "published positive control failed")
        expect_failure(lambda: verify(True), "artifact index")
        change_artifact(root, "README.md", lambda data: data + b"untrusted changes\n")
        expect_failure(lambda: verify(False), "trusted checkout")
        install(published)
        change_summary(root, ("python",), "3.99.99")
        expect_failure(lambda: verify(False), "trusted published capture digest")
        install(published)
        change_artifact(root, "validation.json", lambda data: data.replace(b'"exit": 0', b'"exit": 2', 1))
        expect_failure(lambda: verify(False), "gate differs")
        install(raw)
        require(verify(True)["status"] == "ok", "raw positive control failed")
        expect_failure(lambda: verify(False), "artifact index")
        optimized = subprocess.run([sys.executable, "-B", "-O", str(HERE / "verify.py")],
                                   check=False, capture_output=True, timeout=45)
        require(optimized.returncode == 1 and b"requires Python without optimization" in optimized.stderr,
                "optimized verifier was not rejected")
        count += 8
        for label, mutate, diagnosis in (*tests(), *review33_tests(), *review34_tests(), *review35_tests()):
            install(raw)
            mutate(root)
            try:
                if diagnosis is None:
                    require(verify(True)["status"] == "ok", "raw positive control failed")
                else:
                    expect_failure(lambda: verify(True), diagnosis)
            except ValueError as error:
                raise ValueError(f"{label}: {error}") from error
            count += 1
        if sys.platform == "linux" and "microsoft" in platform.release().lower():
            count += wsl_repro_import()
            count += wsl_cleanup(parent, parse(raw["summary.json"]))
    require(not parent.exists(), "regression temporary directory remains")
    print(prepare.json_bytes({"status": "ok", "tests": count, "temporary_removed": True}).decode(), end="")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"verify-regressions: {error}")
