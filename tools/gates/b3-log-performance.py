"""构建并采样普通 release 日志，保留可移动的逐平台证据。"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import time


REPO = Path(__file__).resolve().parents[2]
BIN = "b3_log_performance"
SOURCE_PATHS = ["core/rust", "stdlib", "tests/fixtures/docs/log", "tests/benchmarks/Cargo.lock",
                "tests/research/concurrency/Cargo.lock", "tools/gates/b3-log-*.py",
                ".github/workflows/maintenance-regression.yml", ".github/workflows/workspace-gates.yml",
                "tools/gates/run.sh"]


def descriptor(path, root=None):
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    label = str(path) if root is None else path.relative_to(root).as_posix()
    return {"path": label, "bytes": path.stat().st_size, "sha256": digest}


def write_json(path, value):
    with path.open("x", encoding="utf-8", newline="\n") as stream:
        json.dump(value, stream, indent=2, ensure_ascii=False, sort_keys=True)
        stream.write("\n")


def run(root, label, argv, cwd, env, *, timeout=None):
    """即使命令失败也保留原始 stdout、stderr、命令和退出码。"""
    stdout = root / f"{label}.stdout.log"
    stderr = root / f"{label}.stderr.log"
    print(f"{cwd} > {subprocess.list2cmdline(argv)}", flush=True)
    start = time.monotonic()
    with stdout.open("xb") as out, stderr.open("xb") as err:
        try:
            status = subprocess.run(argv, cwd=cwd, env=env, stdout=out, stderr=err, check=False,
                                    timeout=timeout)
            exit_code = status.returncode
        except subprocess.TimeoutExpired as error:
            err.write(str(error).encode("utf-8"))
            exit_code = 124
        except OSError as error:
            err.write(str(error).encode("utf-8"))
            exit_code = 127
    write_json(root / f"{label}.json", {
        "argv": argv, "cwd": str(cwd), "exit": exit_code, "elapsed_seconds": time.monotonic() - start,
        "stdout": descriptor(stdout, root), "stderr": descriptor(stderr, root),
    })
    if exit_code != 0:
        print(f"{label} 退出 {exit_code}，见 {stderr}", file=sys.stderr)
    return exit_code


def git(*args):
    prefix = ["cmd.exe", "/d", "/c"] if os.name == "nt" or "XIAO_B3_WINDOWS_GIT" in os.environ else []
    return subprocess.check_output([*prefix, "git", *args], cwd=REPO)


def source_snapshot(paths=SOURCE_PATHS):
    """记录基线 Git 对象，逐个哈希实际检出和本批新增的测量输入。"""
    head = git("rev-parse", "HEAD").strip().decode()
    tree = git("cat-file", "-p", "HEAD").splitlines()[0].split()[1].decode()
    status_args = ("status", "--porcelain=v1", "--untracked-files=all", "-z", "--", *paths)
    files = git("ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", *paths)
    paths = sorted(set(files.decode("utf-8").strip("\0").split("\0")))
    return {"commit": head, "tree": tree, "status": git(*status_args).decode("utf-8").split("\0")[:-1],
            "files": [descriptor(REPO / path, REPO) for path in paths]}


def cargo_assets(root, binary_name=BIN):
    """从本次 Cargo 编译事件定位 VM 实际对应的 rlib 和 native staticlib。"""
    events = []
    for line in (root / "cargo.stdout.log").read_bytes().splitlines():
        if line.startswith(b'{"reason":'):
            event = json.loads(line)
            if event["reason"] == "compiler-artifact":
                events.append(event)
    runtime, = (event for event in events if event["target"]["name"] == "xiao_runtime")
    binary, = (event for event in events if event["target"]["name"] == binary_name)
    for event in (runtime, binary):
        profile = event["profile"]
        if (event["features"] != [] or profile["opt_level"] != "3"
                or profile["debug_assertions"] or profile["test"]):
            raise ValueError("Cargo 事件与普通 release 身份不一致")
    rlib, = (Path(name) for name in runtime["filenames"] if name.endswith(".rlib"))
    static, = (Path(name) for name in runtime["filenames"] if name.endswith((".lib", ".a")))
    return rlib, static, Path(binary["executable"])


def capture_tools(root, env):
    def rust_tool(name):
        rustup = shutil.which("rustup")
        if rustup is not None:
            return subprocess.check_output([rustup, "which", name], cwd=REPO / "core/rust",
                                           env=env, text=True).strip()
        tool = shutil.which(name)
        if tool is None:
            raise ValueError(f"缺少 {name}")
        return tool

    linker = shutil.which("link.exe" if os.name == "nt" else "ld", path=env.get("PATH"))
    if linker is None:
        raise ValueError("缺少原生链接器")
    commands = {
        "rustc": [rust_tool("rustc"), "-vV"],
        "cargo-version": [rust_tool("cargo"), "-V"],
        "clang": [env["XIAO_CLANG"], "--version"],
        "llvm-as": [env["XIAO_LLVM_AS"], "--version"],
        "llc": [env["XIAO_LLC"], "--version"],
        "linker": [linker, "/?" if os.name == "nt" else ("-v" if sys.platform == "darwin" else "--version")],
    }
    tools = {}
    for name, argv in commands.items():
        status = run(root, name, argv, REPO, env)
        # MSVC 的帮助命令返回 1100，版本横幅仍可读取。
        msvc_help = os.name == "nt" and name == "linker" and status == 1100
        apple_ld = sys.platform == "darwin" and name == "linker" and status == 1 and any(
            b"PROGRAM:ld" in (root / f"linker.{stream}.log").read_bytes() for stream in ("stdout", "stderr"))
        if status != 0 and not (msvc_help or apple_ld):
            raise ValueError(f"{name} 版本探测失败")
        tools[name] = {"tool": descriptor(Path(argv[0]).resolve()),
                       "receipt": descriptor(root / f"{name}.json", root)}
    return tools


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--probe", action="store_true")
    args = parser.parse_args()
    root = args.output_dir.resolve()
    root.mkdir(parents=True)
    env = {key: value for key, value in os.environ.items() if not key.startswith("RUST_BIGDECIMAL_")}
    env.update({"XIAO_TARGET_TRIPLE": args.target, "CC_PRINT_OPTIONS": "1",
                "CC_PRINT_OPTIONS_FILE": str(root / "clang-link.log"), "CARGO_TERM_COLOR": "never"})
    ci = {key: env[key] for key in ("GITHUB_SHA", "GITHUB_WORKFLOW_SHA", "GITHUB_RUN_ID",
          "GITHUB_RUN_ATTEMPT", "GITHUB_JOB", "GITHUB_REPOSITORY", "GITHUB_SERVER_URL",
          "RUNNER_OS", "RUNNER_ARCH", "ImageOS", "ImageVersion") if key in env}
    before = source_snapshot()
    write_json(root / "source-before.json", before)
    tools = capture_tools(root, env)
    rustc = (root / "rustc.stdout.log").read_text(encoding="utf-8")
    if not {f"host: {args.target}", "release: 1.96.0"} <= set(rustc.splitlines()):
        raise ValueError("采样要求 Rust 1.96.0，目标须等于实际宿主")
    env["RUSTC"] = tools["rustc"]["tool"]["path"]
    if os.name == "nt":
        env["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"] = tools["linker"]["tool"]["path"]
    cwd = REPO / "core/rust"
    # 独占输出目录只影响采样二进制 crate 的缓存键，保证本次保留真实 rustc 链接命令。
    witness = hashlib.sha256(os.fsencode(root)).hexdigest()[:16]
    cargo = [tools["cargo-version"]["tool"]["path"], "rustc", "--locked", "--release", "--target", args.target, "-vv",
             "--message-format=json", "-p", "xiao-driver", "--bin", BIN, "--", "--print=link-args",
             "-C", f"metadata=b3-log-perf-{witness}"]
    exit_code = run(root, "cargo", cargo, cwd, env)
    if exit_code != 0:
        return exit_code
    rlib, static, executable = cargo_assets(root)
    runtime_root = root / "runtime"
    runtime_root.mkdir()
    shutil.copyfile(rlib, runtime_root / rlib.name)
    shutil.copyfile(static, runtime_root / static.name)
    worker = root / executable.name
    shutil.copy2(executable, worker)
    runtime = {
        "vm": {"cargo_path": str(rlib), "features": [], "file": descriptor(runtime_root / rlib.name, root)},
        "native": {"cargo_path": str(static), "features": [], "file": descriptor(runtime_root / static.name, root)},
    }
    write_json(root / "identity.json", {
        "schema": 1, "target": args.target, "host": platform.platform(), "processor": platform.processor(),
        "profile": "release", "clock": "host", "versions": {"codegen": 29, "archive_index": [1, 1],
                                                               "abi": 65557, "stdlib_interface": 1},
        "runtime": runtime, "vm": descriptor(worker, root), "vm_cargo_path": str(executable),
        "source": descriptor(root / "source-before.json", root),
        "cargo": descriptor(root / "cargo.json", root), "tools": tools, "ci": ci,
    })
    exit_code = run(root, "help", [str(worker), "--help"], REPO, env)
    if exit_code != 0:
        return exit_code
    command = [str(worker), "--output-dir", str(root)]
    if args.probe:
        command.append("--probe")
    exit_code = run(root, "sampling", command, REPO, env)
    after = source_snapshot()
    write_json(root / "source-after.json", after)
    write_json(root / "completion.json", {
        "sampling_exit": exit_code, "source_unchanged": before == after,
        "runtime_unchanged": all(descriptor(root / entry["file"]["path"], root) == entry["file"]
                                 for entry in runtime.values()),
        "clang_link": descriptor(root / "clang-link.log", root) if (root / "clang-link.log").exists() else None,
        "source_after": descriptor(root / "source-after.json", root),
        "sampling": descriptor(root / "sampling.json", root),
        "help": descriptor(root / "help.json", root),
    })
    return exit_code or int(before != after)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        print(f"日志采样准备失败 {error}", file=sys.stderr)
        sys.exit(1)
