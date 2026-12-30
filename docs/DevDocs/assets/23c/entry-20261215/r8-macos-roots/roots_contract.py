"""Shared inputs and receipt contract for the macOS arm64 search-root limit."""

import errno
import hashlib
import json
import os
import re
import stat
import subprocess
import sys
import tempfile
import types
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
ASSETS = HERE.relative_to(REPO).as_posix()
WORKFLOW = ".github/workflows/ollvm-macos-r8-roots.yml"
BATCH = "23C-R8-MACOS-ROOTS"
HEAD = "6abf4c8cfbeaa0b49aa42529fa9f8d93bd688f26"
REPOSITORY = "Programming-Language-Xiao/Xiao"
PUSH_BRANCH = "codex/23a-ollvm-probe"
ROOT_PREFIX = "23c-r8-macos-roots-"
BUILD_MINUTES = 40
JOB_MINUTES = 120
RUNTIME_PREFIX = "R8 Runtime build: "
# ar global header, one member header and at least one 64-bit Mach-O header.
MIN_RUNTIME_BYTES = 8 + 60 + 32

# Load the reviewed inventory helpers into a private module for this batch.
INVENTORY = HERE.with_name("r8-macos-inventory")
INVENTORY_DIGESTS = {
    "r8_contract.py": "08ced7762297ab4b8f258b55a98010a0719639b82870b7023313d20dcd0c4d6b",
    "probe-macos-r8.py": "78623d1119dcd8c3bea43e24c40a5cc2b857cb38668f6f9cd374d392fad89ce0",
    "verify-macos-r8.py": "13253ca34d7f510628656c1736f74d6e35b2e66aac1d3a9efd1a8820d0518974",
}


def inventory_module(filename, name):
    path = INVENTORY / filename
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != INVENTORY_DIGESTS[filename]:
        raise ValueError(f"reviewed inventory helper differs: {path}")
    module = types.ModuleType(name)
    module.__file__ = str(path)
    sys.modules[name] = module
    exec(compile(data, str(path), "exec"), module.__dict__)
    return module


inventory = inventory_module("r8_contract.py", "r8_contract")
from r8_contract import (ARCHIVE_PATHS, CLI_FLAGS, CLI_TIMEOUT, CORE_BUILD_PREFIX, DOMAIN,
                         EXPECTED_CODE, FILE_LIMIT, FIXED, LOG_LIMIT, MANIFEST, MAX_ROOTS,
                         PIPELINE, POLICY, RECIPE, RSS_INTERVAL, SAMPLE, SCHEMA, STEPS,
                         TARGET, TOOL_OVERRIDES, is_absolute_path, is_sha, json_bytes,
                         reject_keys, request_id, require, require_lf, require_unoptimized,
                         sha, sha_bytes, write)

CASES = {"roots-64": "64", "roots-64-hit": "64", "roots-65": "65"}
PROFILES = tuple(dict.fromkeys(CASES.values()))
CANDIDATES = {profile: f"setup/candidate-macos-{profile}.json" for profile in PROFILES}
CORE_LOGS = {profile: f"setup/core-{profile}-build.log" for profile in PROFILES}
# Extend only our private copy of the scanner. Preserve new records even in the
# middle of a log that is too large for the artifact.
inventory.LOG_RECORDS = {
    **inventory.LOG_RECORDS,
    "setup/core-build.log": (("codegen", rb"Compiling xiao-codegen-llvm "),
                             *inventory.LOG_RECORDS["setup/core-build.log"]),
    "setup/prepare.log": (*inventory.LOG_RECORDS["setup/prepare.log"],
                          ("observer", rb'\{"commit":'),
                          ("clang", rb"-- The C compiler identification is "),
                          ("clang++", rb"-- The CXX compiler identification is "),
                          ("clang path", rb"-- Check for working C compiler: "),
                          ("clang++ path", rb"-- Check for working CXX compiler: ")),
}
inventory.LOG_ERROR = re.compile(
    rb"^[ \t]*(?:(?:remote:[ \t]*)?(?:error(?:\[|:)|fatal(?: error)?:)"
    rb"|![ \t]*\[(?:rejected|remote rejected|remote failure)\])", re.M)
SOURCE = "setup/source.json"
ORDER = "setup/root-guard.json"
RUNTIME = "setup/runtime.json"
CANDIDATE_LOG = "setup/candidate.log"
LOGS = ("setup/tools.txt", "setup/snapshot.log", "setup/prepare.log", "setup/bun-install.log",
        CANDIDATE_LOG, *CORE_LOGS.values(), "setup/runtime-build.log", "probe.log")
DATA = (
    SOURCE, ORDER, RUNTIME, FIXED, *CANDIDATES.values(), "setup/host.json", "setup/linker-identity.json",
    "setup/source-identity.json", "setup/fixed-runtime-formula-closure.json", "setup/brew-dependency-scope.json",
    "summary.json", "identity.json", "success.json", "cleanup.json",
    *(f"cases/{case}.{suffix}" for case in CASES for suffix in (
        "stdout.log", "stderr.log", "rss.json", "run.stdout.log", "run.stderr.log")),
)
RAW_FILES = (*DATA, *LOGS)
ARCHIVE_FILES = (*RAW_FILES, "verification.json", "verify.log", "ci.json")
PRELOAD = "request-id.ts"
REQUEST_ENV = "XIAO_R8_MACOS_ROOTS_REQUEST_ID"
SOURCE_ENV = "XIAO_R8_MACOS_ROOTS_SOURCE"
DENIED = {"stat_errno": errno.EACCES, "scandir_errno": errno.EACCES}
CONTEXT_ENV = {
    "sha": "GITHUB_SHA", "ref": "GITHUB_REF", "event": "GITHUB_EVENT_NAME", "repository": "GITHUB_REPOSITORY",
    "run_id": "GITHUB_RUN_ID", "run_attempt": "GITHUB_RUN_ATTEMPT",
    "workflow_ref": "GITHUB_WORKFLOW_REF", "workflow_sha": "GITHUB_WORKFLOW_SHA",
}
TRUSTED_FIELDS = ("run_id", "run_attempt", "sha", "ref", "event")


def parse_json(data):
    """Accept UTF-8 JSON with unique keys and finite numbers."""
    # The reviewed parser also rejects duplicate keys in nested JSON objects.
    value = inventory.parse_json(data.decode("utf-8") if isinstance(data, bytes) else data)
    json.dumps(value, allow_nan=False)
    return value


def load(path):
    return parse_json(path.read_bytes())


def git_blob(repo, path):
    return inventory.git_blob(repo, path, HEAD)


def archive(repo, output):
    subprocess.run([
        "git", "-c", "core.autocrlf=false", "-c", "core.eol=lf", "-c", "tar.umask=0002",
        "archive", "--format=tar", HEAD, "--", *ARCHIVE_PATHS,
    ], cwd=repo, stdout=output, check=True, timeout=120)


def source_record(repo, archive_digest):
    return {"commit": HEAD, "archive_sha256": archive_digest,
            "template_sha256": sha_bytes(git_blob(repo, MANIFEST)), "sample_sha256": sha_bytes(git_blob(repo, SAMPLE))}


def expected_source(repo):
    with tempfile.TemporaryFile() as output:
        archive(repo, output)
        size = os.fstat(output.fileno()).st_size
        output.seek(0)
        return source_record(repo, hashlib.file_digest(output, "sha256").hexdigest()), size


def guard_source(repo):
    """Locate the pinned guard and the operations it precedes on the build path."""
    base = "core/rust/crates/xiao-codegen-llvm/src/obfuscation"
    inputs_path, tools_path, build_path = f"{base}/inputs.rs", f"{base}/tools.rs", f"{base}.rs"
    inputs, tools, build = (git_blob(repo, path) for path in (inputs_path, tools_path, build_path))
    for text, path in ((inputs, inputs_path), (tools, tools_path), (build, build_path)):
        require_lf(text, path)
    limit = inputs.index(f"const SEARCH_ROOTS_MAX: usize = {MAX_ROOTS};".encode())
    new = inputs.index(b"pub fn new(directories: &[PathBuf], budget: &Budget)")
    guard = inputs.index(
        b'if directories.len() > SEARCH_ROOTS_MAX {\n            return Err(failure(7, "identity-resource-budget"));\n        }',
        new,
    )
    visit = inputs.index(b"for directory in directories {", new)
    protection = inputs.index(b"require_immutable(directory)?;", visit)
    canonical = inputs.index(b"std::fs::canonicalize(directory)", visit)
    identity = inputs.index(b"pub(super) fn directory_identity(")
    create = inputs.index(b"let roots = SearchRoots::new(directories, &budget)?;", identity)
    enumerate_roots = inputs.index(b"for directory in roots.directories() {", identity)
    collect = inputs.index(b"collect_directory(", enumerate_roots)
    read = inputs.index(b"std::fs::read_dir(", inputs.index(b"fn collect_directory(", collect))
    require(limit < new < guard < visit < protection < canonical < identity < create < enumerate_roots < collect < read,
            "search-root limit must precede fixture path validation and enumeration")
    embedded = tools.index(b'include_str!("macos.json")')
    manifest = tools.index(b"link_directories: manifest.link_directories.clone(),", embedded)
    link = tools.index(b"let directories = &tools.link_directories;", manifest)
    scan = tools.index(b"super::inputs::directory_identity(directories, deadline)?;", link)
    build_link = build.index(b"tools::link_identity(request, &module, &tools)?;")
    build_cache = build.index(b"if cache.exists() {")
    publish = build.index(b"let published_bytes = publish(")
    require(embedded < manifest < link < scan and build_link < build_cache < publish,
            "build must check the embedded roots before the cache and publication")

    def locations(path, data, **offsets):
        return {"path": path, "sha256": sha_bytes(data),
                "lines": {name: data.count(b"\n", 0, offset) + 1 for name, offset in offsets.items()}}

    return {"max_roots": MAX_ROOTS, "code": EXPECTED_CODE, "phase": "identity-resource-budget",
            "inputs": locations(inputs_path, inputs, limit=limit, guard=guard, path_validation=protection,
                                canonicalize=canonical, guard_call=create, collect=collect, read_dir=read),
            "tools": locations(tools_path, tools, embedded=embedded, manifest_roots=manifest, inventory=scan),
            "build": locations(build_path, build, link_identity=build_link, cache_lookup=build_cache, publish=publish)}


def fixture_paths(work, profile):
    # Preserve the inventory batch's empty baseline root and the fixed SDK root.
    return [*(work / "roots" / f"{i:02d}" for i in range(int(profile) - 2)), work / "fixture"]


def candidate(fixed, work, profile):
    return fixed | {"link_directories": [*map(str, fixture_paths(work, profile)), *fixed["link_directories"]]}


def check_manifest(template, fixed, proposed, work, profile, sdk):
    for manifest in (fixed, proposed):
        for key in ("schema_version", "parameters_version"):
            value = manifest[key]
            require(type(value) is int and 0 <= value <= 255 and value == template[key],
                    f"roots-{profile}: invalid manifest version: {key}")
    baseline = inventory.with_fixture(fixed, work / "fixture")
    inventory.check_manifests(template, fixed, baseline, work / "fixture", sdk)
    expected = candidate(fixed, work, profile)
    roots = expected["link_directories"]
    require(len(roots) == len(set(roots)) == int(profile)
            and json_bytes(proposed) == json_bytes(expected),
            f"roots-{profile}: candidate must only prepend the empty roots in order")


def core_path(work, profile):
    return work / "cores" / profile / "xiao-core"


def core_record(path, manifest, other_manifest):
    data = inventory.executable(path)
    require(manifest in data and other_manifest not in data, f"{path}: expected the matching embedded manifest")
    return {"sha256": sha_bytes(data), "bytes": len(data), "format": "Mach-O arm64",
            "embedded_manifest_sha256": sha_bytes(manifest)}


def runtime_record(path):
    require(stat.S_ISREG(path.lstat().st_mode), "Runtime must be a regular archive")
    size = path.stat().st_size
    require(size >= MIN_RUNTIME_BYTES and size % 2 == 0, "native Runtime archive size")
    with path.open("rb") as handle:
        require(handle.read(8) == b"!<arch>\n", "Runtime archive header")
    arch = subprocess.check_output(["/usr/bin/lipo", "-archs", path], text=True, timeout=30).strip()
    require(arch == "arm64", "Runtime archive architecture")
    return {"sha256": sha(path), "bytes": size, "arch": arch}


def cli_argv(bun, work):
    return [bun, "--preload", str(work / PRELOAD), str(work / "source/cli/ts/src/main.ts"),
            "build", "sub-iterator.xiao", "-o", "sub-iterator", *CLI_FLAGS]


def common_overrides(work, tools):
    cli = work / "cli"
    return {**{env: tools[role]["path"] for role, env in TOOL_OVERRIDES.items()},
            "XIAO_RUNTIME_LIBRARY": str(work / "target/release/libxiao_runtime.a"),
            "XIAO_STDLIB_ROOT": str(work / "source/stdlib"), "XIAO_HOME": str(cli / "home"),
            "XIAO_GLOBAL_CONFIG": str(cli / "home/config.xiao"), "TMPDIR": str(cli / "tmp"),
            SOURCE_ENV: str(work / "source")}


def progress(row):
    fields = ("case", "profile", "root_count", "core_sha256", "request_id", "exit", "seconds", "rss_peak_bytes", "guard")
    return (json.dumps({name: row[name] for name in fields}) + "\n").encode("utf-8")


def semantic_name(name):
    return "setup/core-build.log" if name in CORE_LOGS.values() else name


GIT_FETCH_RECORDS = (b"From ", b"* branch ")
OBSERVER_GIT_RECORDS = (*GIT_FETCH_RECORDS, b"HEAD is now at ")
NINJA_PROGRESS = re.compile(rb"\[[0-9]+/[0-9]+\] ")

# These records may repeat or be absent in a successful log.
EXTRA_RECORDS = {
    "setup/snapshot.log": GIT_FETCH_RECORDS,
    "setup/prepare.log": OBSERVER_GIT_RECORDS,
    "setup/runtime-build.log": (RUNTIME_PREFIX.encode(),),
}


def extra_record(name, line):
    line = line.lstrip(b" \t")
    return line.startswith(EXTRA_RECORDS.get(name, ())) or (
        name == "setup/prepare.log" and NINJA_PROGRESS.match(line) is not None)


def scan_log(path, kind, *, successful):
    data, entry, records = inventory.scan_log(path, kind, successful=successful, additional_record=extra_record)
    if successful and kind in EXTRA_RECORDS:
        checked_records(kind, records, legacy=False)
    if successful and entry is not None:
        check_visible_records(kind, data, entry)
    return data, entry, records


def checked_records(name, records, legacy):
    base = [row for row in records if not extra_record(name, inventory.COLOR.sub(b"", row[1].encode()))]
    if name == "setup/runtime-build.log":
        require(len(records) - len(base) <= 1, f"{name}: duplicate Runtime build record")
    if len(base) == len(records):
        return inventory.checked_log_records(name, records, legacy)
    inventory.checked_log_records(name, base, legacy)
    return b"".join(line.encode().removesuffix(b"\n") + b"\n" for _, line in records)


def check_visible_records(name, data, entry):
    """Check the retained log bytes against the original offsets in the ledger."""
    block = inventory.LOG_BLOCK
    tail_start = entry["bytes"] - block
    gap_size = tail_start - block

    def context_bytes(field, limit):
        encoded = entry.get(field, "")
        require(isinstance(encoded, str) and len(encoded) <= 2 * limit
                and re.fullmatch(r"(?:[0-9a-f]{2})*", encoded), f"{name}: invalid excerpt {field}")
        return bytes.fromhex(encoded)

    prefix = context_bytes("tail_prefix", inventory.LOG_PREFIX_LIMIT + 2)
    require(b"\n" not in prefix and b"\r" not in prefix, f"{name}: invalid excerpt tail prefix")
    segments = ((0, data[:block], False), (tail_start, data[-block:], True))
    if "gap" in entry:
        gap = context_bytes("gap", inventory.LOG_PREFIX_LIMIT)
        raw = data[:block] + gap + data[-block:]
        require(not prefix and len(gap) == gap_size and sha_bytes(raw) == entry["sha256"],
                f"{name}: excerpt gap differs from original log")
        require_lf(raw, name)
        reject_keys(raw, name)
        segments = ((0, raw, True),)
    elif prefix:
        require(gap_size > inventory.LOG_PREFIX_LIMIT, f"{name}: invalid excerpt tail prefix")
    records = {offset: text.encode() for offset, text in entry["records"]}
    for start, chunk, eof in segments:
        offset = start
        lines = chunk.split(b"\n")
        for index, line in enumerate(lines):
            if index < len(lines) - 1:
                line += b"\n"
            elif not eof or not line:
                break
            context = prefix if start == tail_start and index == 0 else b""
            if context and not inventory.PARTIAL_COLOR.fullmatch(context):
                # This fragment continues text already checked by the full scan.
                offset += len(line)
                continue
            clean = inventory.COLOR.sub(b"", context + line)
            if inventory.LOG_ERROR.match(clean):
                raise ValueError(f"{name}: error diagnostic in log excerpt")
            if inventory.log_record_kind(name, clean) is not None or extra_record(name, clean):
                # The tail may start within a recorded line. A visible record
                # with no matching ledger entry cannot attest a complete scan.
                known = records.get(offset)
                if offset == tail_start and known != line:
                    known = next((raw[tail_start - pos:] for pos, raw in records.items()
                                  if pos < tail_start < pos + len(raw)), None)
                require(known == line, f"{name}: semantic log record missing from excerpt ledger")
            offset += len(line)


def context(env):
    return {key: env.get(name) for key, name in CONTEXT_ENV.items()} | {
        "runner": {"os": env.get("RUNNER_OS"), "arch": env.get("RUNNER_ARCH")}}


def check_context(ci, repo):
    require(set(ci) == {*CONTEXT_ENV, "runner"} and ci["repository"] == REPOSITORY
            and ci["runner"] == {"os": "macOS", "arch": "ARM64"}, "CI repository or runner")
    require(isinstance(ci["sha"], str) and re.fullmatch(r"[0-9a-f]{40}", ci["sha"])
            and ci["sha"] not in ("0" * 40, HEAD) and ci["workflow_sha"] == ci["sha"], "CI commit or workflow SHA")
    require(all(isinstance(ci[field], str) and re.fullmatch(r"[1-9][0-9]*", ci[field])
                for field in ("run_id", "run_attempt")), "CI run ID or attempt")
    ref = ci["ref"]
    require(isinstance(ref, str) and ref.startswith("refs/heads/") and "\0" not in ref, "CI branch ref")
    branch = ref.removeprefix("refs/heads/")
    require(branch not in ("", "HEAD") and not branch.startswith("-")
            and subprocess.run(["git", "check-ref-format", ref], cwd=repo, timeout=30,
                               capture_output=True).returncode == 0, "CI branch ref")
    require(ci["event"] == "workflow_dispatch" or (ci["event"] == "push" and branch == PUSH_BRANCH),
            "CI event or push branch")
    require(ci["workflow_ref"] == f"{REPOSITORY}/{WORKFLOW}@{ref}", "CI workflow ref")


def matches_run(name, ci):
    run_id, attempt = ci["run_id"], ci["run_attempt"]
    return (isinstance(run_id, str) and isinstance(attempt, str)
            and re.fullmatch(rf"{ROOT_PREFIX}{re.escape(run_id)}-{re.escape(attempt)}\.[A-Za-z0-9]{{6}}", name))


def runner_root(path):
    temp = Path(os.environ["RUNNER_TEMP"]).resolve(strict=True)
    require(not path.is_symlink() and not path.is_junction(), f"unsafe runner root: {path}")
    root = path.resolve(strict=True)
    require(root.is_dir() and root.parent == temp and matches_run(root.name, context(os.environ))
            and not root.is_relative_to(REPO) and not REPO.is_relative_to(root), f"unsafe runner root: {root}")
    require((root / "receipt").is_dir() and not (root / "receipt").is_symlink()
            and not (root / "receipt").is_junction(), "unsafe receipt directory")
    return root


def isolated_work(root):
    work = root / "work"
    require(not work.is_symlink() and not work.is_junction()
            and (not work.exists() or (work.is_dir() and work.resolve(strict=True) == work)),
            "unsafe work directory")
    return work


def receipt_file(path):
    require(not path.is_symlink() and not path.parent.is_symlink()
            and not path.parent.is_junction() and stat.S_ISREG(path.lstat().st_mode),
            f"not a regular receipt file: {path}")


def bounded(path, *, lf=True):
    receipt_file(path)
    require(path.stat().st_size < FILE_LIMIT, f"receipt file size: {path}")
    data = path.read_bytes()
    require(len(data) < FILE_LIMIT, f"receipt file size: {path}")
    if lf:
        require_lf(data, path)
    reject_keys(data, path)
    if path.suffix == ".json":
        parse_json(data)
    return data


def fingerprint(data, excerpt=None):
    if excerpt is not None:
        return {key: excerpt[key] for key in ("bytes", "sha256")}
    return {"bytes": len(data), "sha256": sha_bytes(data)}
