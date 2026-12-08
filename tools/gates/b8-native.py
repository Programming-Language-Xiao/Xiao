"""以本机发布 Runtime 和隔离测试 Runtime 验证 B8 原生载体。"""

import argparse
from importlib import import_module
import json
import os
from pathlib import Path
import re
import socket
import subprocess
import time

common = import_module("b4-tutorials")
ROOT = common.REPO
PROBE = ROOT / "docs/DevDocs/assets/20o-b8/entry-20261208-b8-3b/probe.c"
ABI = ROOT / "core/rust/crates/xiao-intrinsics/intrinsics.json"
WAIT = 10
CHILD_ENV = {key: os.environ[key] for key in ("SystemRoot",) if key in os.environ}
GET = b"GET /hello HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: text/plain\r\n\r\n"
RESPONSE = (b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n"
            b"Content-Type: text/plain\r\n\r\nok")


def runtime_identity(env, path_key, build_log, features):
    """接受与发布构建消息匹配的原生静态库。"""
    runtime = Path(env[path_key]).resolve()
    events = [json.loads(line) for line in build_log.read_bytes().splitlines()]
    if not any(event["reason"] == "build-finished" and event["success"] for event in events):
        raise ValueError(f"{path_key} 构建未成功")
    if not any(event["reason"] == "compiler-artifact"
               and event["target"]["name"] == "xiao_runtime"
               and event["features"] == features
               and event["profile"]["opt_level"] == "3"
               and not event["profile"]["debug_assertions"]
               and not event["profile"]["test"]
               and runtime in (Path(path).resolve() for path in event["filenames"])
               for event in events):
        raise ValueError(f"{path_key} 与发布构建输出不匹配")
    return {"archive": common.identity(runtime), "build": common.identity(build_log)}


def process(directory, name, argv, env, *, exact=None):
    """保存原始验证输出及退出码，精确入口还需各项计数一致。"""
    result = subprocess.run(argv, cwd=ROOT, env=env, capture_output=True, timeout=1800, check=False)
    (directory / f"{name}.stdout.log").write_bytes(result.stdout)
    (directory / f"{name}.stderr.log").write_bytes(result.stderr)
    outcome = {"exit": result.returncode, "argv": list(map(os.fspath, argv))}
    if exact is not None:
        summaries = re.findall(rb"(?m)^test result: [^\r\n]*", result.stdout)
        outcome["exact_passes"] = len(re.findall(rb"(?m)^test " + exact.encode()
                                                + rb" \.\.\. ok\r?$", result.stdout))
        match = (re.fullmatch(rb"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;.*",
                              summaries[0]) if len(summaries) == 1 else None)
        outcome["counts"] = list(map(int, match.groups())) if match else None
    common.write_json(directory / f"{name}.json", outcome)
    if result.returncode or (exact is not None and
                             (outcome["counts"] != [1, 0, 0] or outcome["exact_passes"] != 1)):
        raise ValueError(f"{name} 验证失败，见 {directory}")
    return result.stdout


def exact(directory, env, crate, target, name, ignored=False):
    """在维护宿主执行一个完整名称的 libtest 用例。"""
    selector = ["--lib"] if target is None else ["--test", target]
    argv = ["cargo", f"+{common.RUST}", "test", "--locked", "--offline", "--manifest-path",
            common.MANIFEST, "-p", crate, *selector, "--", name, "--exact", "--nocapture"]
    if ignored:
        argv.append("--ignored")
    process(directory, name.replace("::", "-"), argv, env, exact=name)


def native_libraries(directory, env, target):
    """沿生产链接器查询 Rust 系统库，追加 Runtime 的宿主 HTTP 依赖。"""
    source = directory / "native-libraries.rs"
    source.write_text("pub fn probe() {}\n", encoding="utf-8")
    stderr = subprocess.run(["rustc", f"+{common.RUST}", "--crate-type=staticlib",
                             "--print=native-static-libs", "--target", target, source,
                             "-o", directory / "native-libraries.a"], env=env, capture_output=True,
                            check=True, timeout=60).stderr
    libraries = stderr.decode("utf-8").split("native-static-libs:", 1)[1].splitlines()[0].split()
    if target.endswith("msvc"):
        libraries = [f"-l{token[:-4]}" for token in libraries if token.lower().endswith(".lib")
                     and not token.startswith("/")]
        libraries += ["-Wl,bcrypt.lib,advapi32.lib,iphlpapi.lib",
                      "-Wl,/NODEFAULTLIB:msvcrt,/NODEFAULTLIB:libucrt,ucrt.lib"]
    elif target.endswith("darwin"):
        libraries.append("-lresolv")
    return libraries


def validate_probe(directory, name, child, stdout, exit_code=0):
    """只保存固定探针输出，响应正文留在本地套接字断言中。"""
    out, err = child.communicate(timeout=WAIT)
    (directory / f"{name}.run.stdout").write_bytes(out)
    (directory / f"{name}.run.stderr").write_bytes(err)
    common.write_json(directory / f"{name}.run.json", {"exit": child.returncode})
    assert child.returncode == exit_code and out.replace(b"\r\n", b"\n") == stdout and not err, name


def run_probe(directory, env, target):
    """链接产品静态库，用两个回环方向和独立启动授权验证 C 入口。"""
    binary = directory / ("probe.exe" if os.name == "nt" else "probe")
    runtime = env["XIAO_RUNTIME_LIBRARY"]
    clang = env["XIAO_CLANG"]
    libs = native_libraries(directory, env, target)
    link = [clang, "-target", target, "-std=c11", "-Wall", "-Wextra", "-Werror",
            PROBE, runtime, *libs, "-o", binary]
    process(directory, "c-link", link, env)
    common.write_json(directory / "probe-artifact.json", common.identity(binary))
    child_args = dict(env=CHILD_ENV, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    with socket.socket() as listener:
        listener.settimeout(WAIT)
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        url = f"http://127.0.0.1:{listener.getsockname()[1]}/hello"
        with subprocess.Popen([binary, "client", url], **child_args) as child:
            with listener.accept()[0] as peer:
                peer.settimeout(WAIT)
                with peer.makefile("rb") as reader:
                    assert reader.readline() == b"GET /hello HTTP/1.1\r\n"
                    while (line := reader.readline()) != b"\r\n":
                        assert line
                peer.sendall(RESPONSE)
            validate_probe(directory, "client", child, b"HTTP C ABI client passed\n")
    marker = directory / "port.txt"
    with subprocess.Popen([binary, "server", marker], **child_args) as child:
        until = time.monotonic() + WAIT
        while not marker.is_file() or not marker.stat().st_size:
            assert time.monotonic() < until and child.poll() is None
            time.sleep(0.005)
        with socket.create_connection(("127.0.0.1", int(marker.read_text())), timeout=WAIT) as peer:
            peer.sendall(GET)
            with peer.makefile("rb") as stream:
                assert stream.readline() == b"HTTP/1.1 200 OK\r\n"
                while (line := stream.readline()) != b"\r\n":
                    assert line
                assert stream.read() == b"ok"
        validate_probe(directory, "server", child, b"HTTP C ABI server passed\n")
    with subprocess.Popen([binary, "denied"], **child_args) as child:
        validate_probe(directory, "denied", child, b"")
    nonce = "d8" * 16
    cancel_env = dict(CHILD_ENV, XIAO_INTERNAL_RUN_ENVIRONMENT_NONCE=nonce,
                      XIAO_INTERNAL_RUN_CANCEL_FILE=str(directory / "cancel"))
    with subprocess.Popen([binary, f"--__xiao-run-control={nonce}"],
                          **dict(child_args, env=cancel_env)) as child:
        validate_probe(directory, "cancel", child, b"HTTP C ABI status=8 exit=2\n", 2)

    declarations = json.loads(ABI.read_text(encoding="utf-8"))["intrinsics"]
    expected = {row["abi_symbol"] for row in declarations if row["kind"] == "http"}
    listing = process(directory, "abi-symbols", [env["XIAO_LLVM_NM"], "--defined-only",
                      "--extern-only", "--format=posix", runtime], env)
    observed = set(re.findall(rb"(?m)^_?(xiao_runtime_http_\w+)\s+[Tt]\s", listing))
    assert {symbol.decode("ascii") for symbol in observed} == expected and len(expected) == 19
    common.write_json(directory / "http-symbols.json", sorted(expected))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", required=True, choices=common.TARGETS)
    parser.add_argument("--output-dir", required=True, type=Path)
    parser.add_argument("--runtime-build-log", required=True, type=Path)
    parser.add_argument("--fixture-build-log", required=True, type=Path)
    args = parser.parse_args()
    directory = args.output_dir.resolve()
    directory.mkdir(parents=True)
    env = {key: value for key, value in os.environ.items()
           if not key.startswith("RUST_BIGDECIMAL_") and key != "XIAO_ACTIVE_ENV"}
    env.update(CARGO_TERM_COLOR="never", XIAO_STDLIB_ROOT=str(ROOT / "stdlib"),
               XIAO_TARGET_TRIPLE=args.target, XIAO_B8_3B_EVIDENCE=str(directory),
               XIAO_HOME=str(directory / "home"))
    rustc = subprocess.check_output(["rustc", f"+{common.RUST}", "-vV"], env=env, text=True)
    if f"host: {args.target}" not in rustc.splitlines():
        raise ValueError("rustc 宿主与验收目标不符")
    for key in (*common.TOOLS, "XIAO_B8_FIXTURE_LIBRARY", "XIAO_LLVM_NM"):
        env[key] = str(Path(env[key]).resolve(strict=True))
    common.write_json(directory / "identity.json", {
        "target": args.target, "rustc": rustc,
        "product": runtime_identity(env, "XIAO_RUNTIME_LIBRARY", args.runtime_build_log, []),
        "fixture": runtime_identity(env, "XIAO_B8_FIXTURE_LIBRARY", args.fixture_build_log, ["b8-evidence"]),
        "tools": {key: common.identity(Path(env[key]))
                  for key in ("XIAO_CLANG", "XIAO_LLVM_AS", "XIAO_LLC", "XIAO_LLVM_NM")},
    })
    for crate, name, target, ignored in (
        ("xiao-runtime", "abi::abi_http::tests::b8_3b_http_abi", None, False),
        ("xiao-codegen-llvm", "native_metadata::tests::b8_3b_native_metadata_network", None, False),
        ("xiao-driver", "carrier::b8_3b_carriers", "20o_b8_vm", False),
        ("xiao-driver", "b8_3a_http_vm", "20o_b8_vm", False),
        ("xiao-driver", "carrier::b8_3b_native_tutorials", "20o_b8_vm", True),
    ):
        exact(directory, env, crate, target, name, ignored)
    run_probe(directory, env, args.target)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
