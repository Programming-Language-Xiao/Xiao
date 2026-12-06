"""绑定复审源码、锁、平台、工具、构建产物和回执文件的摘要。"""

import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess

from replay import LOGS, RECEIPT, REPO, digest, save_json


REVIEWED = "05cc16c004c851e915f614ced385f37ce214ff60"
FREEZE = "fbfa8c68"
B7 = "docs/DevDocs/assets/20o-b7"
CRATES = "core/rust/crates"
B7_FILES = [
    ".gitattributes", ".cargo/config.toml", "core/rust/Cargo.toml", "core/rust/Cargo.lock",
    f"{CRATES}/xiao-package/Cargo.toml",
    "tests/benchmarks/Cargo.toml", "tests/benchmarks/Cargo.lock",
    "docs/DevDocs/20o-b7-security-plan.md", "docs/DevDocs/20o-b7-0-freeze.md",
    "docs/DevDocs/20d-capability-context.md", "tools/gates/b7-tutorials.py",
    f"{B7}/entry-20261204-b7-0", f"{B7}/entry-20261204-b7-contract",
    "tests/fixtures/compatibility/b7",
]
REFERENCE_FILES = {
    "xiao-runtime": ("abi.rs", "abi_data.rs", "abi_env.rs", "abi_time.rs", "abi_value_validation.rs",
                     "memory/mod.rs", "operation_control.rs", "resources.rs", "time.rs"),
    "xiao-codegen-llvm": ("toolchain.rs",),
    "xiao-driver": ("protocol/verify.rs", "protocol/run.rs"),
    "xiao-vm": ("semantics/exec.rs", "semantics/data_intrinsics.rs"),
    "xiao-xar": ("runner.rs", "lib.rs"),
}


def git(*args):
    return subprocess.check_output(["cmd.exe", "/d", "/c", "git", *args], cwd=REPO, timeout=30)


def file_id(path):
    return {"bytes": path.stat().st_size, "sha256": digest(path)}


def registry_sources():
    cache = Path(os.environ.get("CARGO_HOME", str(Path.home() / ".cargo"))) / "registry/src"
    paths = {
        "ring-0.17.14": ("Cargo.toml", "src/rand.rs", "src/aead/less_safe_key.rs"),
        "getrandom-0.2.17": ("Cargo.toml", "src/lib.rs", "src/getrandom.rs", "src/windows.rs", "src/getentropy.rs"),
        "rustls-0.23.48": ("Cargo.toml", "src/lib.rs", "src/client/tls13.rs", "src/common_state.rs"),
        "ureq-3.4.2": ("Cargo.toml",),
        "subtle-2.6.1": ("Cargo.toml", "src/lib.rs"),
        "zeroize-1.9.2": ("Cargo.toml", "src/lib.rs"),
        "webpki-roots-1.0.12": ("Cargo.toml", "src/lib.rs"),
    }
    return {f"{crate}/{rel}": file_id(matches[0])
            for crate, files in paths.items() for rel in files if (matches := sorted(cache.glob(f"*/{crate}/{rel}")))}


def tool_id(name, args):
    path = Path(shutil.which(name))
    result = subprocess.run([path, *args], capture_output=True, timeout=30)
    return {"path": str(path), **file_id(path), "exit": result.returncode,
            "version": (result.stdout or result.stderr).decode("utf-8", errors="replace").strip()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot", type=Path)
    args = parser.parse_args()
    snapshot = args.snapshot.resolve()
    LOGS.mkdir(exist_ok=True)
    head = git("rev-parse", "HEAD").decode().strip()
    tree = git("show", "-s", "--format=%T", REVIEWED).decode().strip()
    checkout_tree = git("show", "-s", "--format=%T", "HEAD").decode().strip()
    delta = git("diff", "--name-status", REVIEWED, head)
    (LOGS / "worktree-head-delta.log").write_bytes(delta)
    (LOGS / "worktree-head-linker.diff").write_bytes(git("diff", REVIEWED, head, "--",
                                                       f"{CRATES}/xiao-codegen-llvm/src/toolchain.rs"))
    tracked = git("status", "--porcelain=v1", "--untracked-files=no")
    (LOGS / "worktree-tracked-status.log").write_bytes(tracked)
    changed = git("diff", "--name-only", FREEZE, REVIEWED, "--", "core/rust", "stdlib", "docs/UseDocs",
                  "docs/DevDocs", "tests/benchmarks", "tests/fixtures/compatibility/b7", "tools/gates")
    selection = B7_FILES + changed.decode("utf-8").splitlines()
    selection.extend(f"{CRATES}/{crate}/src/{path}" for crate, files in REFERENCE_FILES.items() for path in files)
    git_files = git("ls-tree", "-r", "-z", REVIEWED).decode("utf-8").split("\0")
    files = {}
    for row in filter(None, git_files):
        metadata, rel_path = row.split("\t", 1)
        if not any(rel_path == prefix or rel_path.startswith(f"{prefix}/") for prefix in selection):
            continue
        _, kind, sha1 = metadata.split()
        if kind != "blob":
            continue
        path = snapshot / rel_path
        data = path.read_bytes()
        same_blob = hashlib.sha1(f"blob {len(data)}\0".encode() + data).hexdigest() == sha1
        work_path = REPO / rel_path
        files[rel_path] = {"git_blob": sha1, "snapshot_matches_blob": same_blob, **file_id(path),
                           "worktree_sha256": digest(work_path) if work_path.is_file() else None}

    frozen = f"{B7}/entry-20261204-b7-0"
    signoff = json.loads((snapshot / frozen / "signoff.json").read_bytes())
    assert files[f"{frozen}/freeze.json"]["sha256"] == signoff["freeze_sha256"]
    assert files["docs/DevDocs/20o-b7-0-freeze.md"]["sha256"] == signoff["contract_sha256"]
    locks = {rel: files[rel] for rel in ("core/rust/Cargo.lock", "tests/benchmarks/Cargo.lock")}
    release = snapshot / "core/rust/target/release"
    products = {path.relative_to(snapshot).as_posix(): file_id(path) for path in (
        release / "xiao_runtime.lib", release / "libxiao_runtime.rlib", release / "xiao-core.exe",
    ) if path.is_file()}
    tutorials = snapshot / "target/b7-sec/tutorials"
    for pattern in ("*.exe", "*.map", "*.ll", "*.bin", "*.xiao", "*.stdout", "*.stderr", "*.json"):
        for path in sorted(tutorials.rglob(pattern)):
            if not path.parts[len(tutorials.parts)].startswith("release-b7b_"):
                continue  # 首轮共用证据目录，最终每条精确入口有独立目录。
            products[path.relative_to(snapshot).as_posix()] = file_id(path)
    repo_archive = snapshot.parent / f"{REVIEWED[:8]}-lf.tar"
    identity = {
        "schema_version": 1, "reviewed_utc": datetime.now(timezone.utc).isoformat(),
        "reviewed_commit": REVIEWED, "reviewed_tree": tree,
        "worktree_head": head, "worktree_tree": checkout_tree,
        "worktree_tracked_clean": not tracked, "head_delta": delta.decode().splitlines(),
        "snapshot": {"relative_path": snapshot.relative_to(REPO).as_posix(),
                     "archive": file_id(repo_archive) if repo_archive.is_file() else None,
                     "command": ["cmd /c git -c core.autocrlf=false -c core.eol=lf archive", REVIEWED]},
        "locks": locks, "platform": {"target": "x86_64-pc-windows-msvc", "host": platform.platform(),
                                      "machine": platform.machine(), "ci_run_job_attempt": None},
        "tools": {name: tool_id(name, options) for name, options in {
            "rustc": ["+1.96.0", "-vV"], "cargo": ["+1.96.0", "-V"], "clang": ["--version"],
            "llvm-as": ["--version"], "llc": ["--version"], "llvm-nm": ["--version"],
            "llvm-objdump": ["--version"], "llvm-ar": ["--version"], "python": ["--version"],
        }.items()},
        "rustc_binary": file_id(Path(subprocess.check_output(["rustup", "which", "--toolchain", "1.96.0", "rustc"],
                                                            text=True, timeout=30).strip())),
        "files": files, "registry_sources": registry_sources(), "products": products,
        "evidence": {path.relative_to(RECEIPT).as_posix(): file_id(path)
                     for folder in ("logs", "probes") for path in sorted((RECEIPT / folder).glob("*"))
                     if path.is_file()},
    }
    assert all(item["snapshot_matches_blob"] for item in files.values())
    save_json(RECEIPT / "identity.json", identity)
    print(f"{len(files)} source/contract files; {len(products)} products; {len(identity['evidence'])} evidence files")


if __name__ == "__main__":
    main()
