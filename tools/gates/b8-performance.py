"""采集回环 HTTP 的 VM、原生 O0/O3 调用时间与进程 RSS。"""

import argparse
from concurrent.futures import ThreadPoolExecutor
from importlib import import_module
import json
import os
from pathlib import Path
import platform
from queue import Empty, Queue
import socket
from statistics import median
import subprocess
import sys
from threading import Thread
import time

b3 = import_module("b3-module-performance")
native = import_module("b8-native")
common = native.common
evidence = b3.evidence
SCALES = {"http": (32, 64), "https": (4, 8, 16), "tls-feed": (4, 8, 16)}
LIMITS = {"vm": 3, "native-o0": 3.5, "native-o3": 3.5}
PROCESSES = 5
RSS_LIMIT = 64 * 2**20
HOST_NS_LIMIT = 250_000_000
MASK = {"http": 0x2e, "https": 0x12e, "tls-feed": 0x122}
WAIT = 15


def workload(scheme, size):
    entropy = '''first = monotonic("ns")
secret = csprng.read(32)
entropy_ns = monotonic("ns") - first
csprng.destroy(secret)
''' if scheme != "http" else 'entropy_ns = 0\n'
    if scheme == "tls-feed":
        # B7 合法的不完整握手片段，单次 feed 的输入恰为目标字节数。
        return f'''import std.tls as tls
import std.csprng as csprng
from std.time import monotonic
{entropy}
fragment = [22, 3, 3, 64, 0, 2, 0, 63, 252]
while len(fragment) < {size}
    array_push(fragment, 0)
first = monotonic("ns")
session = tls.client("server.xiao.test", "", 5000)
open_ns = monotonic("ns") - first
hello = tls.take_output(session, 4096)
first = monotonic("ns")
phase = tls.feed(session, fragment)
feed_ns = monotonic("ns") - first
first = monotonic("ns")
tls.destroy(session)
close_ns = monotonic("ns") - first
print(len(hello) > 5 and phase == "handshaking")
print(open_ns)
print(feed_ns)
print(0)
print(0)
print(close_ns)
print(entropy_ns)
'''
    request = "request_tls" if scheme == "https" else "request"
    return f'''import std.http as http
from std.args import argv
from std.time import monotonic
{ 'import std.csprng as csprng' if scheme == 'https' else '' }

url = argv()[0]
{entropy}
first = monotonic("ns")
client = http.client_open()
open_ns = monotonic("ns") - first
first = monotonic("ns")
response = http.{request}(client, "GET", url, [], [], 5000)
request_ns = monotonic("ns") - first
first = monotonic("ns")
body = http.response_body(response)
body_ns = monotonic("ns") - first
ok = http.response_status(response) == 200 and len(body) == {size}
if ok
    ok = body[0] == 73 and body[{size - 1}] == 73
first = monotonic("ns")
http.response_close(response)
response_close_ns = monotonic("ns") - first
first = monotonic("ns")
http.client_close(client)
close_ns = monotonic("ns") - first
print(ok)
print(open_ns)
print(request_ns)
print(body_ns)
print(response_close_ns)
print(close_ns)
print(entropy_ns)
'''


def plain_peer(listener, child, size):
    until = time.monotonic() + WAIT
    while True:
        try:
            peer, _ = listener.accept()
            break
        except TimeoutError:
            if child.poll() is not None or time.monotonic() >= until:
                raise
    with peer:
        b3.require(peer.getpeername()[0] == "127.0.0.1"
                   and peer.getsockname()[0] == "127.0.0.1", "非回环对端")
        peer.settimeout(WAIT)
        with peer.makefile("rb") as stream:
            b3.require(stream.readline(4096) == b"GET /sample HTTP/1.1\r\n", "请求行不符")
            for _ in range(64):
                line = stream.readline(4096)
                b3.require(line, "请求头提前结束")
                if line == b"\r\n":
                    break
            else:
                raise ValueError("请求头未结束")
            head = f"HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n"
            peer.sendall(head.encode() + b"I" * size)


def execute(directory, command, env, runner, scheme, size):
    with (directory / "stdout.log").open("xb") as out, (directory / "stderr.log").open("xb") as err:
        if scheme == "tls-feed":
            return subprocess.run(command, input=b"1\n0\n", stdout=out, stderr=err,
                                  env=env, cwd=directory, timeout=WAIT)
        if scheme == "http":
            with socket.socket() as listener, ThreadPoolExecutor(max_workers=1) as pool:
                listener.bind(("127.0.0.1", 0))
                listener.listen()
                listener.settimeout(0.2)
                url = f"http://127.0.0.1:{listener.getsockname()[1]}/sample"
                argv = [*command, url]
                with subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=out, stderr=err,
                                      env=env, cwd=directory) as child:
                    peer = pool.submit(plain_peer, listener, child, size)
                    try:
                        child.communicate(b"1\n0\n", timeout=WAIT)
                        if child.returncode == 0:
                            peer.result()
                        return subprocess.CompletedProcess(argv, child.returncode)
                    finally:
                        if child.poll() is None:
                            child.kill()
                            child.wait()
        with (directory / "peer.stderr.log").open("xb") as peer_err:
            peer = subprocess.Popen([runner, "b8-tls-peer", str(size)], stdout=subprocess.PIPE,
                                    stderr=peer_err, env=env, cwd=directory)
            try:
                ready = Queue()
                Thread(target=lambda: ready.put(peer.stdout.readline()), daemon=True).start()
                line = ready.get(timeout=WAIT)
                (directory / "peer.stdout.log").write_bytes(line)
                port = int(line)
                b3.require(0 < port < 65536, "TLS 对端端口无效")
                url = f"https://server.xiao.test:{port}/sample"
                result = subprocess.run([*command, url], input=b"1\n0\n", stdout=out,
                                        stderr=err, env=dict(env, XIAO_B8_TEST_LOOPBACK_TLS="1"),
                                        cwd=directory, timeout=WAIT)
                b3.require(peer.wait(timeout=WAIT) == 0, "TLS 回环对端失败")
                return result
            finally:
                if peer.poll() is None:
                    peer.kill()
                peer.wait()
                peer.stdout.close()


def sample(directory, command, env, runner, scheme, size):
    directory.mkdir(parents=True)
    report = {"schema": 2, "kind": "sample", "scheme": scheme,
              "passed": False, "argv_prefix": command, "body_bytes": size}
    try:
        result = execute(directory, command, env, runner, scheme, size)
        report.update(exit=result.returncode, argv=result.args)
        b3.require(result.returncode == 0, "工作进程执行失败")
        baseline, measured = map(json.loads, (directory / "stderr.log").read_bytes().splitlines())
        for frame in (baseline, measured):
            b3.check_memory(frame["memory"])
        b3.require(baseline["event"] == "baseline" and measured["event"] == "sample"
                   and measured["repeats"] == 1 and baseline["pid"] > 0
                   and baseline["memory"]["method"] == measured["memory"]["method"]
                   and baseline["memory"]["peak_bytes"] <= measured["memory"]["peak_bytes"],
                   "独立进程采样协议不符")
        ok, opened, request, body, response_close, close, entropy = (
            directory / "stdout.log").read_bytes().splitlines()
        opened, request, body, response_close, close = map(
            int, (opened, request, body, response_close, close))
        entropy = int(entropy)
        b3.require(entropy > 0 if scheme != "http" else entropy == 0, "熵采样无效")
        b3.require(ok == b"true" and request > 0 and min(opened, body, response_close, close) >= 0,
                   "回环结果或计时错误")
        rss = measured["memory"]["peak_bytes"] - baseline["memory"]["current_bytes"]
        host = max(opened, request, body, response_close, close)
        report.update(baseline=baseline, measured=measured, client_open_ns=opened,
                      request_ns=request, response_body_ns=body, response_close_ns=response_close,
                      client_close_ns=close, incremental_rss_bytes=rss,
                      host_work_upper_bound_ns=host,
                      external_dns_ns=0, external_transport_ns=0,
                      transport_wait_ns=request if scheme != "tls-feed" else 0,
                      transport_wait_measurement_kind="inclusive_loopback_request_upper_bound",
                      loopback_transport_wait_upper_bound_ns=request if scheme != "tls-feed" else 0,
                      entropy_ns=entropy,
                      network_scope={"target": result.args[-1] if scheme != "tls-feed" else None,
                                     "address": "127.0.0.1" if scheme != "tls-feed" else None,
                                     "resolver_branch": "fixture_literal" if scheme == "https"
                                     else "numeric_literal" if scheme == "http" else "no_transport",
                                     "proof": "../../../../network-proof.json"},
                      passed=rss <= RSS_LIMIT and host <= HOST_NS_LIMIT)
        if scheme == "tls-feed":
            report.update(tls_feed_ns=request, entropy_bearing_call_upper_bound_ns=opened,
                          handshake_call_upper_bound_ns=opened)
        elif scheme == "https":
            report["handshake_request_upper_bound_ns"] = request
    except (OSError, ValueError, KeyError, TypeError, Empty, subprocess.TimeoutExpired) as error:
        report["error"] = str(error)
        report["passed"] = False
    evidence.write_json(directory / "sample.json", report)
    return report


def command_path(events, name):
    matching = [row["executable"] for row in events if row.get("reason") == "compiler-artifact"
                and row["target"]["name"] == name and row.get("executable")]
    path, = matching
    return Path(path).resolve(strict=True)


def run(args, root):
    target = args.target
    b3.require(b3.TARGETS.get(platform.system()) == target, "目标须等于当前宿主")
    # Bind the zero external waits to the actual branches, not a prose assertion.
    branches = {
        "core/rust/crates/xiao-runtime-http/src/http/client/mod.rs": [
            'None if super::fixture::local_name(target.origin.host.as_str())',
            'dns::Addresses::literal(std::net::Ipv4Addr::LOCALHOST.into())?',
            'Some(addresses) => addresses,', 'None => dns::resolve('],
        "core/rust/crates/xiao-runtime-http/src/http/fixture.rs": [
            'const NAME: &str = "server.xiao.test";',
            'name == NAME', 'fixture.tls', 'socket.peer_addr()?.ip().is_loopback()'],
        "core/rust/crates/xiao-runtime-http/src/http/client/dns.rs": [
            'pub(super) fn literal('],
        "core/rust/crates/xiao-driver/src/bin/b3_module_performance.rs": [
            'xiao_runtime_http::b8_evidence::with_loopback(true, |_| {}, run)',
            'TcpListener::bind((Ipv4Addr::LOCALHOST, 0))'],
    }
    proof = {}
    for name, markers in branches.items():
        path = b3.REPO / name
        source = path.read_text(encoding="utf-8")
        b3.require(all(marker in source for marker in markers), "网络分界源码已变化")
        proof[name] = {"identity": common.identity(path), "branches": markers}
    evidence.write_json(root / "network-proof.json", {
        "sources": proof,
        "http": {"target": "127.0.0.1", "resolver": "numeric literal bypass"},
        "https": {"target": "server.xiao.test", "fixture_env": "XIAO_B8_TEST_LOOPBACK_TLS=1",
                  "mapped_literal": "127.0.0.1", "resolver": "fixture literal bypass"},
        "tls-feed": {"target": None, "socket_operations": 0},
        "external_dns_ns": 0, "external_transport_ns": 0,
        "loopback_wait": "request_ns is an inclusive upper bound, not an exact poll duration",
    })
    env = {key: value for key, value in os.environ.items()
           if key != "XIAO_ACTIVE_ENV" and not key.startswith("RUST_BIGDECIMAL_")}
    env.update(XIAO_TARGET_TRIPLE=target, XIAO_STDLIB_ROOT=str(b3.REPO / "stdlib"),
               CARGO_TERM_COLOR="never")
    env["RUSTUP_TOOLCHAIN"] = common.RUST
    tools = evidence.capture_tools(root, env)
    rustc = (root / "rustc.stdout.log").read_text(encoding="utf-8")
    b3.require(f"host: {target}" in rustc.splitlines(), "rustc 宿主不符")
    env["RUSTC"] = tools["rustc"]["tool"]["path"]
    if os.name == "nt":
        env["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"] = tools["linker"]["tool"]["path"]
    core_name, http_name = native.archives.archive_names(target)
    product = args.product.resolve(strict=True)
    fixture = args.fixture.resolve(strict=True)
    nm = env["XIAO_LLVM_NM"]
    archives = {scheme: native.runtime_identity(path / core_name, path / "http" / http_name,
                                                path / "cargo.stdout.log", target, scheme == "https", nm)
                for scheme, path in (("http", product), ("https", fixture))}
    cargo = [tools["cargo-version"]["tool"]["path"], "build", "--locked", "--offline", "--release",
             "--manifest-path", common.MANIFEST, "-p", "xiao-driver", "--bin", b3.BIN,
             "--features", "b8-evidence", "--message-format=json"]
    b3.require(evidence.run(root, "cargo", cargo, b3.REPO, env, timeout=1800) == 0,
               "采样器构建失败")
    events = [json.loads(line) for line in (root / "cargo.stdout.log").read_bytes().splitlines()]
    runner = command_path(events, b3.BIN)
    worker = root / "worker.o"
    compile_worker = [env["XIAO_CLANG"], "-target", target, "-std=c11", "-O2", "-c",
                      str(b3.DRIVER_BIN / "b3_module_worker.c"), "-o", str(worker)]
    b3.require(evidence.run(root, "worker", compile_worker, b3.REPO, env, timeout=WAIT) == 0,
               "原生 RSS 采样入口构建失败")
    evidence.write_json(root / "identity.json", {
        "platform": platform.platform(), "target": target, "tools": tools, "archives": archives,
        "runner": common.identity(runner), "worker": common.identity(worker),
        "python": common.identity(Path(sys.executable).resolve()),
        "source": evidence.source_snapshot(("tools/gates/b8-*.py", "tools/gates/b3-*.py",
                                            "core/rust", "stdlib", ".github/workflows/maintenance-regression.yml")),
        "ci": {key: env.get(key) for key in ("GITHUB_SHA", "GITHUB_RUN_ID", "GITHUB_JOB",
                                            "XIAO_B8_JOB_ID", "GITHUB_RUN_ATTEMPT")},
    })
    child_env = {key: env[key] for key in ("SYSTEMROOT", "WINDIR") if key in env}
    matrix = {}
    for scheme, scales in SCALES.items():
        archive_dir = fixture if scheme == "https" else product
        build_env = dict(env, XIAO_RUNTIME_LIBRARY=str(archive_dir / core_name),
                         XIAO_B8_PERF_HTTP_ARCHIVE=str(archive_dir / "http" / http_name))
        groups = matrix[scheme] = {mode: {"sizes": {}} for mode in LIMITS}
        for kib in scales:
            task = root / scheme / str(kib)
            task.mkdir(parents=True)
            (task / "workload.xiao").write_text(workload(scheme, kib * 1024), encoding="utf-8")
            build = [str(runner), "build", str(task), str(MASK[scheme]), str(worker), "b8-4b2"]
            build_exit = evidence.run(task, "build", build, b3.REPO, build_env, timeout=180)
            for mode, group in groups.items():
                image = task / ("workload.xiaoc" if mode == "vm" else f"o{mode[-1]}{b3.EXE}")
                if not image.is_file() or (mode != "vm" and build_exit):
                    group["sizes"][kib] = {"state": "build_failed", "build_exit": build_exit}
                    continue
                modules = (["tls,time,csprng"] if scheme == "tls-feed"
                           else ["http,args,time" + (",csprng" if scheme == "https" else ""),
                                 "b8-performance"])
                command = ([str(runner), "vm", str(image), str(MASK[scheme]), *modules]
                           if mode == "vm" else [str(image)])
                paths = [task / mode / str(i) for i in range(1, PROCESSES + 1)]
                rows = [sample(path, command, child_env, str(runner), scheme, kib * 1024)
                        for path in paths]
                group["sizes"][kib] = {
                    "state": "passed" if all(row["passed"] for row in rows) else "failed",
                    "image": evidence.descriptor(image, root),
                    "samples": [evidence.descriptor(path / "sample.json", root) for path in paths],
                    "median_request_ns": median(row["request_ns"] for row in rows)
                    if all("request_ns" in row for row in rows) else None,
                }
        for mode, group in groups.items():
            sizes = group["sizes"]
            group["doubling"] = {}
            for small, large in zip(scales, scales[1:]):
                first, last = (sizes[kib].get("median_request_ns") for kib in (small, large))
                ratio = last / first if first and last else None
                group["doubling"][f"{small}-{large}"] = {
                    "ratio": ratio, "limit": LIMITS[mode],
                    "passed": ratio is not None and ratio <= LIMITS[mode],
                }
            group["passed"] = (all(row["state"] == "passed" for row in sizes.values())
                               and all(row["passed"] for row in group["doubling"].values()))
    return matrix


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", required=True, choices=common.TARGETS)
    for name in ("output-dir", "product", "fixture", "pressure"):
        parser.add_argument(f"--{name}", required=True, type=Path)
    args = parser.parse_args()
    root = args.output_dir.resolve()
    root.mkdir(parents=True)
    report = {"schema": 2, "kind": "performance", "target": args.target, "passed": False,
              "processes_per_size": PROCESSES, "rss_limit_bytes": RSS_LIMIT,
              "host_work_limit_ns": HOST_NS_LIMIT}
    try:
        report["matrix"] = run(args, root)
        pressure = json.loads(args.pressure.read_bytes())
        report["pressure"] = common.identity(args.pressure.resolve())
        report["cancellation"] = pressure["cancellation"]
        report["http_exchange_checks_passed"] = (
            all(group["passed"] for groups in report["matrix"].values() for group in groups.values())
            and pressure["passed"])
        report["external_wait_and_entropy_breakdown"] = {
            "external_dns_ns": 0, "external_transport_ns": 0,
            "network_proof": "network-proof.json",
            "transport_wait_ns": "inclusive loopback request upper bound; no subtraction from host limit",
            "entropy_ns": "same-process std.csprng.read(32); excludes TLS internal entropy",
            "host_work": "unchanged max API duration including loopback wait and TLS internal entropy",
        }
        report["passed"] = report["http_exchange_checks_passed"]
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        report["error"] = str(error)
        print(f"B8 性能门禁：{error}", file=sys.stderr)
    evidence.write_json(root / "performance.json", report)
    return int(not report["passed"])


if __name__ == "__main__":
    raise SystemExit(main())
