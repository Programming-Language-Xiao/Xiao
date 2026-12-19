"""Replay REVIEW-15 through REVIEW-15g receipt mutations in temporary copies."""

import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
EVIDENCE_HEAD = "c9aa38fdfcb667c0741a1eaf813b6ed7dfe59993"
CHANGED_INPUT_HEAD = "2e620d96eda67ad84ffadf9f42f412ade4ad9a1c"


def save_json(path, value):
    path.write_bytes((json.dumps(value, indent=2) + "\n").encode())


def reindex(summary, path):
    value = hashlib.sha256(path.read_bytes()).hexdigest()
    summary["artifacts"][path.name] = value
    return value


def wrong_archive_and_stage(_, summary, rows):
    summary["archive_sha256"] = "0" * 64
    rows["bytes-over"]["stage"] = "link-text-size"


def wrong_fixed_root(receipt, summary, _):
    manifest = receipt / "linux-64.json"
    value = json.loads(manifest.read_bytes())
    value["link_directories"][1] = "/missing-r8-admit-fixed-root"
    save_json(manifest, value)
    summary["candidates"]["64"]["manifest_sha256"] = reindex(summary, manifest)
    cargo = receipt / "cargo-64.log"
    lines = cargo.read_bytes().splitlines()
    cargo.write_bytes(b"\n".join([*lines[:-1], json.dumps(summary["candidates"]["64"]).encode()]) + b"\n")
    reindex(summary, cargo)


def wrong_inventory_target(receipt, summary, _):
    path = receipt / "fixed-inventory.json"
    inventory = json.loads(path.read_bytes())
    inventory["roots"][0]["files"][0][1] = "/missing-r8-admit-resolved/Mcrt1.o"
    save_json(path, inventory)
    reindex(summary, path)


def invented_directory(receipt, summary, _):
    path = receipt / "fixed-inventory.json"
    inventory = json.loads(path.read_bytes())
    inventory["roots"][0]["directories"][0] += "-fabricated"
    save_json(path, inventory)
    reindex(summary, path)


def nonempty_stderr(receipt, summary, _):
    path = receipt / "roots-64.stderr.log"
    path.write_bytes(b"unexpected CLI stderr\n")
    reindex(summary, path)


def changed_stdout(receipt, summary, _):
    path = receipt / "roots-64.stdout.log"
    original = path.read_bytes()
    changed = original.replace(b'"request_id":"', b'"request_id":"different-', 1)
    if original == changed:
        raise RuntimeError("CLI stdout request ID was not modified")
    path.write_bytes(changed)
    reindex(summary, path)


def wrong_filter(_, __, rows):
    trace = rows["roots-65"]["trace_argv"]
    trace[trace.index("-P") + 1] = "/wrong/core-65"


def inline_streams(receipt, summary, rows):
    summary["schema_version"] = 2
    summary["checkout_path"] = rows["roots-64"]["argv"][1].removesuffix("/cli/ts/src/main.ts")
    trace = rows["roots-65"]["trace_argv"]
    summary["trace_command"] = trace[:trace.index("-f")]
    for name, row in rows.items():
        row["core_path"] = summary["candidates"][row["candidate"]]["core_path"]
        row["cli_streams"] = {f"{stream}_hex": (receipt / f"{name}.{stream}.log").read_bytes().hex()
                              for stream in ("stdout", "stderr")}


def wrong_inline_stdout(receipt, summary, rows):
    inline_streams(receipt, summary, rows)
    changed_stdout(receipt, summary, rows)


def rewrite_trace_line(receipt, summary, rows, number, pattern, replacement, *, case="lookups-over", shard=0):
    path = receipt / rows[case]["trace"]["files"][shard]
    lines = gzip.decompress(path.read_bytes()).splitlines(keepends=True)
    index = number - 1
    changed, count = re.subn(pattern, replacement, lines[index], count=1)
    if count != 1 or changed == lines[index]:
        raise RuntimeError(f"{path.name} line {number} did not match the mutation")
    lines[index] = changed
    path.write_bytes(gzip.compress(b"".join(lines), mtime=0))
    reindex(summary, path)


def wrong_lookup_syscall(receipt, summary, rows):
    rewrite_trace_line(
        receipt, summary, rows, 8,
        rb'^([0-9]+\.[0-9]+ )statx\((AT_FDCWD<[^>]+>, "[^"]+/libxiao_r8_admit_hit\.so"), '
        rb'[^\n]+\) (= -1 ENOENT [^\n]+)$',
        rb"\1openat(\2, O_RDONLY|O_CLOEXEC) \3",
    )


def wrong_lookup_metadata(receipt, summary, rows, *, directory):
    rewrite_trace_line(
        receipt, summary, rows, 135,
        rb'(?<=", AT_STATX_SYNC_AS_STAT, STATX_ALL, )\{([^{}]*)stx_mode=S_IFREG\|0644, stx_size=8, \.\.\.\}'
        rb"(?=\) = 0 )",
        rb"{\1stx_mode=S_IFDIR|0755, stx_size=4096, ...}" if directory else b"{}",
    )


def wrong_lookup_time(receipt, summary, rows, *, reversed_order):
    # The line 9 mutation stays after execve and falls 1 us before line 8.
    number, timestamp = (9, b"1797696483.616505") if reversed_order else (8, b"1.000000")
    rewrite_trace_line(receipt, summary, rows, number, rb"^[0-9]+\.[0-9]{6}(?= statx\()", timestamp)


def wrong_lookup_mask(receipt, summary, rows, *, replacement):
    rewrite_trace_line(receipt, summary, rows, 135,
                       rb"(?<=\{)stx_mask=STATX_ALL\|STATX_MNT_ID, ", replacement)


def wrong_tail_mask(receipt, summary, rows, replacement, *, line=12_804):
    rewrite_trace_line(receipt, summary, rows, line,
                       rb"(?<=\{)stx_mask=STATX_ALL\|STATX_MNT_ID, ", replacement,
                       case="bytes-over", shard=1)


def wrong_tail_result(receipt, summary, rows):
    rewrite_trace_line(receipt, summary, rows, 12_804,
                       rb"(?<=stx_size=1, \.\.\.\}\) )= 0 (?=<)", b"= -1 EIO (Input/output error) ",
                       case="bytes-over", shard=1)


def wrong_sparse_descriptor_mask(receipt, summary, rows):
    rewrite_trace_line(receipt, summary, rows, 29,
                       rb"(?<=AT_EMPTY_PATH, STATX_ALL, \{)stx_mask=STATX_ALL\|STATX_MNT_ID, ",
                       b"stx_mask=STATX_TYPE, ", case="bytes-exact")


def wrong_sparse_eof_result(receipt, summary, rows):
    rewrite_trace_line(receipt, summary, rows, 12_797,
                       rb'(?<=", 1\) )= 0 (?=<)', b"= -1 EIO (Input/output error) ",
                       case="bytes-over", shard=1)


def wrong_tail_time(receipt, summary, rows, timestamp):
    rewrite_trace_line(receipt, summary, rows, 12_804,
                       rb'^[0-9]+\.[0-9]{6}(?= statx\([^,]+, "[^"]+/z-over\.bin", AT_STATX_SYNC_AS_STAT, )',
                       timestamp, case="bytes-over", shard=1)


def wrong_tail_line_order(receipt, summary, rows):
    path = receipt / rows["bytes-over"]["trace"]["files"][1]
    lines = gzip.decompress(path.read_bytes()).splitlines(keepends=True)
    eof_index, tail_index = 12_796, 12_803
    if b'", 1) = 0 <0.000148>' not in lines[eof_index] or b'z-over.bin",' not in lines[tail_index]:
        raise RuntimeError(f"{path.name}: missing EOF read or tail metadata")
    lines.insert(eof_index, lines.pop(tail_index))
    path.write_bytes(gzip.compress(b"".join(lines), mtime=0))
    reindex(summary, path)


def change_sparse_read_duration(receipt, summary, rows, case, shard, number, duration):
    rewrite_trace_line(
        receipt, summary, rows, number,
        rb"^([0-9]+\.[0-9]{6} read\(.*\) = [0-9]+ <)[0-9]+\.[0-9]{6}(>)$",
        rb"\g<1>" + duration + rb"\2", case=case, shard=shard,
    )


def replay(base, label, mutate, expected, diagnosis="", optimize=False):
    receipt = base / label
    receipt.mkdir()
    summary = json.loads((HERE / "summary.json").read_bytes())
    for name in summary["artifacts"]:
        shutil.copyfile(HERE / name, receipt / name)
    rows = {row["case"]: row for row in summary["records"]}
    mutate(receipt, summary, rows)
    save_json(receipt / "summary.json", summary)
    command = [sys.executable, "-B", *(["-O"] if optimize else []),
               str(HERE / "verify.py"), "--receipt", str(receipt)]
    quote = subprocess.list2cmdline if os.name == "nt" else shlex.join
    print(f"\n{label}\n+ {quote(command)}", flush=True)
    result = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", timeout=180)
    print(f"exit={result.returncode}")
    if result.stdout:
        print(result.stdout, end="")
    if result.stderr:
        print(result.stderr, end="")
    passed = (json.loads(result.stdout)["status"] == "ok" if expected == 0
              else result.stdout == "" and diagnosis in result.stderr)
    if result.returncode != expected or not passed:
        raise SystemExit(f"{label}: unexpected verification result")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--checkout-git", type=Path, help="check the WSL probe's checkout with host git.exe")
    args = parser.parse_args()
    if args.checkout_git:
        probe = runpy.run_path(str(HERE / "probe.py"))
        commit = probe["checked_checkout"](args.checkout_git)
        print(f"probe.checked_checkout({str(args.checkout_git)!r}): accepted checkout_head={commit}")
    scenarios = [
        ("C42-bad-archive-and-stage", wrong_archive_and_stage, 1, "source archive SHA-256 mismatch"),
        ("C42-optimized-bad-receipt", wrong_archive_and_stage, 1, "requires Python without optimization", True),
        ("C43-candidate-fixed-root", wrong_fixed_root, 1, "candidate 64 manifest differs"),
        ("C43-missing-resolved-target", wrong_inventory_target, 1, "fixed inventory differs"),
        ("C43-fabricated-directory", invented_directory, 1, "fixed inventory differs"),
        ("C44-unindexed-trace", lambda _, s, __: s["artifacts"].pop("bytes-over.trace-01.log.gz"),
         1, "trace shard coverage mismatch"),
        ("C44-nonempty-stderr", nonempty_stderr, 1, "CLI stderr must be empty"),
        ("C44-archived-stdout", changed_stdout, 1, "archived CLI stdout differs"),
        ("C44-inline-streams", inline_streams, 0),
        ("C44-inline-stdout-mismatch", wrong_inline_stdout, 1, "inline CLI streams differ"),
        ("C45-runtime-override", lambda _, s, __: s["cli_env"].update(
            XIAO_RUNTIME_LIBRARY="/wrong/libxiao_runtime.a"), 1, "CLI environment overrides mismatch"),
        ("C45-roots-65-filter", wrong_filter, 1, "roots-65: trace argv or -P filter mismatch"),
        ("C46-equivalent-checkout", lambda _, s, __: s.update(checkout_head=EVIDENCE_HEAD), 0),
        ("C46-changed-input-checkout", lambda _, s, __: s.update(checkout_head=CHANGED_INPUT_HEAD),
         1, "differs in production inputs"),
        ("C48-lookup-statx-replaced-by-openat", wrong_lookup_syscall,
         1, "unexpected lookup syscall openat"),
        ("C49-lookup-directory-hit", lambda r, s, rows: wrong_lookup_metadata(r, s, rows, directory=True),
         1, "trace line 135: statx success requires regular file metadata"),
        ("C49-lookup-empty-metadata", lambda r, s, rows: wrong_lookup_metadata(r, s, rows, directory=False),
         1, "trace line 135: statx success requires regular file metadata"),
        ("C50-lookup-before-execve", lambda r, s, rows: wrong_lookup_time(r, s, rows, reversed_order=False),
         1, "trace line 8: timestamp precedes candidate core execve"),
        ("C50-lookup-reversed-time", lambda r, s, rows: wrong_lookup_time(r, s, rows, reversed_order=True),
         1, "trace line 9: timestamp moved backwards"),
        ("C51-lookup-inode-only-mask",
         lambda r, s, rows: wrong_lookup_mask(r, s, rows, replacement=b"stx_mask=STATX_INO, "),
         1, "trace line 135: stx_mask must include STATX_TYPE and STATX_SIZE"),
        ("C51-lookup-missing-mask", lambda r, s, rows: wrong_lookup_mask(r, s, rows, replacement=b""),
         1, "trace line 135: statx success requires a single stx_mask field"),
        ("C52-tail-inode-only-mask", lambda r, s, rows: wrong_tail_mask(r, s, rows, b"stx_mask=STATX_INO, "),
         1, "stx_mask must include STATX_SIZE"),
        ("C52-tail-missing-mask", lambda r, s, rows: wrong_tail_mask(r, s, rows, b""),
         1, "statx success requires a single stx_mask field"),
        ("C52-tail-failed-statx", wrong_tail_result, 1, "expected successful statx metadata (return 0)"),
        ("C52-tail-nofollow-missing-mask", lambda r, s, rows: wrong_tail_mask(r, s, rows, b"", line=12_803),
         1, "statx success requires a single stx_mask field"),
        ("C52-sparse-descriptor-missing-size-bit", wrong_sparse_descriptor_mask, 1, "stx_mask must include STATX_SIZE"),
        ("C52-sparse-failed-eof-read", wrong_sparse_eof_result, 1, "expected successful sparse read"),
        # The archived EOF starts at .687432 and takes .000148 s.
        ("C53-tail-during-eof-read", lambda r, s, rows: wrong_tail_time(r, s, rows, b"1797695992.687506"),
         1, "tail metadata must start after EOF read completion (1797695992.687580)"),
        ("C53-tail-at-eof-start", lambda r, s, rows: wrong_tail_time(r, s, rows, b"1797695992.687432"),
         1, "tail metadata must start after EOF read completion (1797695992.687580)"),
        ("C53-tail-at-eof-completion", lambda r, s, rows: wrong_tail_time(r, s, rows, b"1797695992.687580"),
         1, "tail metadata must start after EOF read completion (1797695992.687580)"),
        ("C53-tail-record-before-eof", wrong_tail_line_order, 1, "tail metadata appears before the EOF read in the trace"),
        # The final data read starts at .686977; EOF starts at .687432 and tail statx at .693976.
        ("C54-final-read-overlaps-eof-and-tail",
         lambda r, s, rows: change_sparse_read_duration(r, s, rows, "bytes-over", 1, 12_796, b"0.007000"),
         1, "sparse read starts at 1797695992.687432 before previous read on line 32796 completes at 1797695992.693977"),
        # End the first EOF one microsecond after the first read of the second pass starts.
        ("C54-reads-overlap-across-passes",
         lambda r, s, rows: change_sparse_read_duration(r, s, rows, "bytes-exact", 0, 5_604, b"53.288524"),
         1, "sparse read starts at 1797696177.926355 before previous read on line 5604 completes at 1797696177.926356"),
        ("C54-eof-starts-at-previous-completion",
         lambda r, s, rows: change_sparse_read_duration(r, s, rows, "bytes-over", 1, 12_796, b"0.000455"), 0),
    ]
    with tempfile.TemporaryDirectory(prefix="xiao-r8-admit-fix15-") as temporary:
        for scenario in scenarios:
            replay(Path(temporary), *scenario)
    print(f"\n{len(scenarios)} cases met their expected results; temporary receipts removed")


if __name__ == "__main__":
    main()
