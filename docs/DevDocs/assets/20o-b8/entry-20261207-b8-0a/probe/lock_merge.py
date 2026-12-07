"""只在隔离副本预合并两份产品锁并比较目标特性。"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tomllib

TARGETS = ("x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-apple-darwin")
LOCKS = ("core/rust/Cargo.lock", "tests/benchmarks/Cargo.lock")
MANIFEST = "core/rust/crates/xiao-runtime/Cargo.toml"
BENCHMARK = "tests/benchmarks/Cargo.toml"
ADDITIONS = {
    "httparse": 'httparse = { version = "=1.10.1", optional = true, default-features = false, features = ["std"] }\n',
    "c-ares": 'c-ares = { version = "=13.1.0", optional = true, default-features = false, features = ["vendored", "build-cmake"] }\n',
}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def packages(path):
    return {f"{p['name']}@{p['version']}": p for p in tomllib.loads(path.read_text(encoding="utf-8"))["package"]}


def features(log):
    result = {}
    for line in log.read_text(encoding="utf-8").splitlines():
        match = re.match(r"^([^ ]+) v([^ ]+)(?: \([^)]*\))?\|(.*)$", line)
        if match:
            name, version, raw = match.groups()
            raw = raw.removesuffix(" (*)").removesuffix("(*)").strip()
            result.setdefault(f"{name}@{version}", set()).update(filter(None, raw.split(",")))
    return {name: sorted(values) for name, values in sorted(result.items())}


def delta(before, after):
    return {
        "added": {name: after[name] for name in sorted(after.keys() - before.keys())},
        "removed": {name: before[name] for name in sorted(before.keys() - after.keys())},
        "changed": {name: {"before": before[name], "after": after[name]}
                    for name in sorted(before.keys() & after.keys()) if before[name] != after[name]},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repo", type=Path)
    parser.add_argument("copy", type=Path)
    parser.add_argument("cargo_home", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    repo, copy, out = args.repo.resolve(), args.copy.resolve(), args.out.resolve()
    if copy.exists():
        raise SystemExit("copy 必须是新的目录")
    copy.mkdir(parents=True)
    out.mkdir(parents=True, exist_ok=False)
    git = ["cmd", "/d", "/c", "git"] if os.name == "nt" else ["git"]
    files = subprocess.check_output(git + ["ls-files", "-z", "--", "core/rust", "tests/benchmarks"], cwd=repo)
    for name in files.decode("utf-8").split("\0"):
        if name:
            destination = copy / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(repo / name, destination)
    env = dict(os.environ, CARGO_HOME=str(args.cargo_home.resolve()), CARGO_TARGET_DIR=str(copy / "target"),
               CARGO_NET_OFFLINE="true", CARGO_TERM_COLOR="never")
    originals = {name: (repo / name).read_bytes() for name in (*LOCKS, MANIFEST, BENCHMARK)}
    receipt = {"copies": len([name for name in files.split(b"\0") if name]),
               "original_sha256": {name: digest(repo / name) for name in originals}, "variants": {}, "commands": []}

    def run(label, arguments):
        cmd = ["cargo", "+1.96.0", *arguments, "--offline"]
        result = subprocess.run(cmd, cwd=copy, env=env, capture_output=True, timeout=180)
        stdout, stderr = out / (label + ".stdout.log"), out / (label + ".stderr.log")
        stdout.write_bytes(result.stdout)
        stderr.write_bytes(result.stderr)
        receipt["commands"].append({"name": label, "argv": cmd, "exit": result.returncode})
        if result.returncode:
            raise RuntimeError(f"{label} exit={result.returncode}; {stderr}")
        return stdout

    try:
        for variant, additions in [("baseline", ()), ("httparse", ("httparse",)), ("httparse-cares", ("httparse", "c-ares"))]:
            for name, raw in originals.items():
                (copy / name).write_bytes(raw)
            if additions:
                manifest = (copy / MANIFEST).read_text(encoding="utf-8")
                feature = ", ".join(f'"dep:{name}"' for name in additions)
                manifest = manifest.replace("[features]\n", f"[features]\nb8-http-probe = [{feature}]\n", 1)
                marker = "\n".join(line for line in manifest.splitlines() if line.startswith("[target.") and line.endswith(".dependencies]") and "macos" in line)
                assert marker and '\n' not in marker
                manifest = manifest.replace(marker + "\n", marker + "\n" + "".join(ADDITIONS[x] for x in additions), 1)
                (copy / MANIFEST).write_text(manifest, encoding="utf-8", newline="\n")
                benchmark = (copy / BENCHMARK).read_text(encoding="utf-8")
                benchmark += '\n[features]\nb8-http-probe = ["xiao-runtime/b8-http-probe"]\n'
                (copy / BENCHMARK).write_text(benchmark, encoding="utf-8", newline="\n")
            summary = {"direct_dependencies": [ADDITIONS[x].strip() for x in additions], "locks": {}, "features": {}}
            receipt["variants"][variant] = summary
            for root, lock in zip(("workspace", "benchmark"), LOCKS):
                manifest_path = str(Path(lock).with_name("Cargo.toml"))
                # 初次只准隔离副本更新锁，后面的全部目标图都锁定运行。
                feature_name = "xiao-runtime/b8-http-probe" if root == "workspace" else "b8-http-probe"
                enabled = ["--features", feature_name] if additions else []
                if additions:
                    run(f"{variant}-{root}-resolve", ["tree", "--manifest-path", manifest_path, "--target", TARGETS[0], "-e", "normal,build", *enabled])
                new_lock = copy / lock
                locked = out / f"{variant}-{root}.lock"
                shutil.copy2(new_lock, locked)
                before = packages(repo / lock)
                after = packages(new_lock)
                assert set(additions) <= set(after["xiao-runtime@0.1.0"].get("dependencies", []))
                summary["locks"][root] = {"sha256": digest(new_lock), "changes": delta(before, after)}
                for target in TARGETS:
                    command = ["tree", "--locked", "--manifest-path", manifest_path, "--target", target,
                               "--prefix", "none", "--format", "{p}|{f}", "-e", "normal,build"]
                    scope = ["--workspace"] if root == "workspace" else []
                    log = run(f"{variant}-{root}-{target}", command + scope + enabled)
                    summary["features"][f"{root}/{target}"] = features(log)
                    assert summary["features"][f"{root}/{target}"].keys() <= after.keys()
                    if root == "workspace":
                        log = run(f"{variant}-runtime-{target}", command + ["-p", "xiao-runtime", *enabled])
                        summary["features"][f"runtime/{target}"] = features(log)
                    if additions:
                        log = run(f"{variant}-{root}-{target}-disabled", command + scope)
                        before_features = receipt["variants"]["baseline"]["features"][f"{root}/{target}"]
                        assert features(log) == before_features
                assert digest(new_lock) == summary["locks"][root]["sha256"]
            if variant != "baseline":
                baseline = receipt["variants"]["baseline"]["features"]
                summary["feature_changes"] = {key: delta(baseline[key], value) for key, value in summary["features"].items()}
    finally:
        receipt["product_unchanged"] = all((repo / name).read_bytes() == raw for name, raw in originals.items())
        (out / "merge.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    assert receipt["product_unchanged"]
    print("isolated lock/feature merge complete")


if __name__ == "__main__":
    main()
