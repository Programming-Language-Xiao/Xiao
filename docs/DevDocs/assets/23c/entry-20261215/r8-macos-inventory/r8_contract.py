"""Pinned inputs and receipt paths for the macOS R8 cases."""

import hashlib
import json
import re
import subprocess
import tempfile
from pathlib import PurePosixPath

BATCH = "23C-R8-MACOS-INVENTORY"
HEAD = "aa34571e367ba20d34ca2524cdcd64e3fc25f1f3"
MANIFEST = "core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json"
RECIPE = "docs/DevDocs/assets/23b/entry-20261213"
UPSTREAM = "docs/DevDocs/assets/23a-ollvm/entry-20261213-fix2"
SAMPLE = "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
ARCHIVE_PATHS = (
    ".cargo/config.toml", "core/rust", "stdlib", "cli/ts", "package.json", "bun.lock",
    "tsconfig.json", "tools/repo-check", "tools/doc-coverage", SAMPLE,
    *(f"{RECIPE}/{name}" for name in (
        "prepare-macos-product.py", "prepare-observer.py", "source-identity.json", "source-files.json",
        "xollvm-observation.patch", "macos-formula-closure.json", "macos-lld-source.json",
        "manifest-history/macos-before-fix3.json",
    )),
    *(f"{UPSTREAM}/{name}" for name in ("macos/brew-llvm.json", "source/files.json", "xollvm-cmake.patch")),
)

DOMAIN = "xiao.obfuscation.v1"
POLICY = "23c-128x-64MiB-300s-1GiB-v1"
CLI_FLAGS = ("-O0", "-sub", "--obf-seed", "1", "--json")
TOOL_OVERRIDES = {"clang": "XIAO_CLANG", "llvm-as": "XIAO_LLVM_AS", "llc": "XIAO_LLC", "opt": "XIAO_OPT"}
EXPECTED_CODE = "X11-CLI-OBF-007"
CASES = {
    "baseline-miss": None,
    "baseline-hit": None,
    "inventory-entries": "identity-resource-budget",
    "inventory-depth": "identity-directory-depth",
    "inventory-bytes": "identity-resource-budget",
}
MAX_ENTRIES = 20_000
MAX_DEPTH = 16
MAX_BYTES = 2 * 1024**3
MAX_ROOTS = 64
MAX_LOOKUPS = 65_536
FILE_LIMIT = 1024**2
CLI_TIMEOUT = 380
RSS_INTERVAL = 0.05
STEPS = ("snapshot", "prepare", "build", "probe", "cleanup", "verify")

FIXED = "setup/compiled-macos-manifest.json"
CANDIDATE = "setup/candidate-macos-manifest.json"
SETUP_LOGS = (
    "setup/tools.txt", "setup/snapshot.log", "setup/prepare.log", "setup/bun-install.log",
    "setup/candidate.log", "setup/core-build.log", "setup/runtime-build.log",
)
LOGS = (*SETUP_LOGS, "probe.log", "verify.log")
CASE_FILES = tuple(f"cases/{case}.{suffix}" for case in CASES for suffix in (
    "stdout.log", "stderr.log", "rss.json", "run.stdout.log", "run.stderr.log",
))
DATA = (
    "setup/source.json", FIXED, CANDIDATE, "setup/host.json", "setup/linker-identity.json",
    "setup/source-identity.json", "setup/fixed-runtime-formula-closure.json", "setup/brew-dependency-scope.json",
    "summary.json", "identity.json", "success.json", "cleanup.json",
    *CASE_FILES,
)


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def json_bytes(value):
    return (json.dumps(value, indent=2) + "\n").encode("utf-8")


def write(path, value):
    path.write_bytes(json_bytes(value))


def git_blob(repo, path):
    return subprocess.check_output(["git", "show", f"{HEAD}:{path}"], cwd=repo, timeout=30)


def archive(repo, output):
    subprocess.run([
        "git", "-c", "core.autocrlf=false", "-c", "core.eol=lf", "-c", "tar.umask=0002",
        "archive", "--format=tar", HEAD, "--", *ARCHIVE_PATHS,
    ], cwd=repo, stdout=output, check=True, timeout=120)


def archive_sha(repo):
    with tempfile.TemporaryFile() as output:
        archive(repo, output)
        output.seek(0)
        return hashlib.file_digest(output, "sha256").hexdigest()


def with_fixture(fixed, fixture):
    return fixed | {"link_directories": [str(fixture), *fixed["link_directories"]]}


def check_manifests(template, fixed, candidate, fixture, sdk):
    generated = {"files", "build_state", "link_directories", "http_link_inputs", "link_inputs_before", "link_inputs_after"}
    assert {k: v for k, v in fixed.items() if k not in generated} == {
        k: v for k, v in template.items() if k not in generated
    }, "fixed observer manifest identity"
    assert fixed["build_state"] == "ready" and fixed["llvm"] == "23.1.7"
    assert fixed["host"] == "macos-aarch64" and fixed["manifest_variant"] == "23b-observer-v1"
    assert sdk.is_absolute() and sdk.suffix == ".sdk"
    sdk_libraries = sdk / "usr/lib"
    assert fixed["link_directories"] == [str(sdk_libraries)] and fixture != sdk_libraries
    for key, names in (("link_inputs_before", ("crt1.o", "crti.o")), ("link_inputs_after", ("crtn.o",)),
                       ("http_link_inputs", ("libresolv.tbd",))):
        configured = fixed[key]
        allowed = [str(sdk_libraries / name) for name in names]
        assert [path for path in allowed if path in configured] == configured, key
    assert candidate == with_fixture(fixed, fixture), "candidate must only prepend a fixture root"
    files = fixed["files"]
    for role in (*TOOL_OVERRIDES, "plugin", "linker", "formula-closure", "sdk-tool"):
        assert sum(row["role"] == role for row in files) == 1, role
    assert len({row["path"] for row in files}) == len(files), "duplicate material path"
    assert all(PurePosixPath(row["path"]).is_absolute() and is_sha(row["sha256"]) for row in files)


def is_sha(value):
    return isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value) is not None


def reject_keys(data, name):
    if re.search(br"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----", data):
        raise ValueError(f"private key material in {name}")
