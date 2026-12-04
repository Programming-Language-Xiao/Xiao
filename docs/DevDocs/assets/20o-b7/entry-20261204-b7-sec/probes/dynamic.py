"""构建并运行独立的 Windows C ABI、AEAD、TLS 进程内探针。"""

import argparse
import json
from pathlib import Path
import secrets
import subprocess

import replay
from replay_snapshot import environment


def capture(label, args, root, env, private_arg=None):
    result = subprocess.run(args, cwd=root, env=env, capture_output=True, timeout=180)
    paths = {stream: f"{label}.{stream}.log" for stream in ("stdout", "stderr")}
    for stream, path in paths.items():
        output = getattr(result, stream)
        if private_arg:
            output = output.replace(private_arg.encode(), b"<test control token>")
        (replay.LOGS / path).write_bytes(output)
    command = [str(arg) for arg in args]
    if private_arg:
        command = [arg.replace(private_arg, "<test control token>") for arg in command]
    print(f"{label}: {result.returncode}", flush=True)
    return {"command": command, "exit": result.returncode, **paths}


def only(items):
    (item,) = items
    return item


def tls_peer_library(release):
    for path in sorted((release / ".fingerprint").glob("rustls-*/lib-rustls.json")):
        features = json.loads(json.loads(path.read_bytes())["features"])
        if set(features) == {"ring", "std", "tls12"}:
            library = release / "deps" / f"lib{path.parent.name}.rlib"
            if library.is_file():
                return library
    raise FileNotFoundError("先复跑 TLS 发布单测以取得对端库")


def graph_libraries():
    names = {"xiao_runtime", "rustls", "log"}
    paths = {}
    source = replay.LOGS / "core-build.stdout.log"
    for line in source.read_text(encoding="utf-8-sig").splitlines():
        row = json.loads(line)
        if row.get("reason") == "compiler-artifact" and row["target"]["name"] in names:
            name = row["target"]["name"]
            paths[name] = Path(only([path for path in row["filenames"] if path.endswith(".rlib")]))
    if set(paths) != names:
        raise ValueError("xiao-core 的 Cargo 发布构建日志缺少合并依赖")
    return paths


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot", type=Path)
    args = parser.parse_args()
    root = args.snapshot.resolve()
    replay.REPO = root
    replay.RELEASE = root / "core/rust/target/release"
    replay.WORK = root / "target/b7-sec"
    replay.LOGS.mkdir(exist_ok=True)
    replay.WORK.mkdir(parents=True, exist_ok=True)
    env = environment()
    snapshot_assets = root / replay.RECEIPT.relative_to(replay.RECEIPT.parents[4]).parent
    env["B7_SEC_FIXTURES"] = (snapshot_assets / "entry-20261204-b7-5/fixtures").as_posix()
    specs = []
    here = Path(__file__).resolve().parent
    runtime = Path(env["XIAO_RUNTIME_LIBRARY"])
    env["PATH"] = str(Path(env["VCTOOLSINSTALLDIR"]) / "bin/Hostx64/x64") + ";" + env["PATH"]
    for name, source in (("c-abi", here / "c_abi.c"),
                         ("c-fixed", snapshot_assets / "entry-20261204-b7-6b/probe.c")):
        executable = replay.WORK / f"{name}.exe"
        compiler = [env["XIAO_CLANG"], "--target=x86_64-pc-windows-msvc", "-std=c17", "-fms-runtime-lib=static",
                    "-O2", source, runtime, "-Wl,ntdll.lib,userenv.lib,ws2_32.lib,dbghelp.lib,bcrypt.lib,advapi32.lib",
                    "-o", executable]
        specs.append((name, executable, compiler))
    executable = replay.WORK / "kernel.exe"
    dependencies = replay.RELEASE / "deps"
    intrinsics = only(sorted(dependencies.glob("libxiao_intrinsics-*.rlib")))
    peer = tls_peer_library(replay.RELEASE)
    library = replay.RELEASE / "libxiao_runtime.rlib"
    compiler = ["rustc", "+1.96.0", "--edition=2024", "-C", "opt-level=2", "-L", f"dependency={dependencies}",
                "--extern", f"xiao_runtime={library}", "--extern", f"xiao_intrinsics={intrinsics}",
                "--extern", f"rustls={peer}", here / "kernel.rs", "-o", executable]
    specs.append(("kernel", executable, compiler))

    merged = graph_libraries()
    executable = replay.WORK / "kernel-merged.exe"
    compiler = ["rustc", "+1.96.0", "--edition=2024", "--cfg", "b7_log", "-C", "opt-level=2", "-L",
                f"dependency={dependencies}", "--extern", f"xiao_intrinsics={intrinsics}"]
    for name, path in merged.items():
        compiler += ["--extern", f"{name}={path}"]
    compiler += [here / "kernel.rs", "-o", executable]
    specs.append(("kernel-merged", executable, compiler))

    data = {"runtime_sha256": replay.digest(runtime), "runtime_rlib_sha256": replay.digest(library),
            "peer": {"name": peer.name, "sha256": replay.digest(peer)},
            "core_graph": {name: {"name": path.name, "sha256": replay.digest(path)}
                           for name, path in merged.items()}, "probes": {}}
    for name, executable, command in specs:
        case = data["probes"][name] = {"build": capture(f"probe-{name}-build", command, root, env)}
        if case["build"]["exit"] == 0:
            case["sha256"] = replay.digest(executable)
            case["run"] = capture(f"probe-{name}", [executable], root, env)
            if name == "c-fixed":
                token = secrets.token_hex(16)
                sentinel = replay.WORK / "cancel-probe.txt"
                sentinel.unlink(missing_ok=True)
                control = dict(env, XIAO_INTERNAL_RUN_CANCEL_FILE=str(sentinel),
                               XIAO_INTERNAL_RUN_ENVIRONMENT_NONCE=token)
                case["cancel"] = capture("probe-c-fixed-cancel", [executable, f"--__xiao-run-control={token}"],
                                         root, control, private_arg=token)
        replay.save_json(replay.LOGS / "dynamic.json", data)
    return int(any(case.get("run", {}).get("exit", 1) for case in data["probes"].values())
               or data["probes"]["c-fixed"].get("cancel", {}).get("exit") != 2)


if __name__ == "__main__":
    raise SystemExit(main())
