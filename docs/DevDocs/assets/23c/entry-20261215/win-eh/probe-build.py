"""Build Windows EH model variants from the frozen xollvm source in isolated directories."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

REPO = Path(__file__).resolve().parents[6]
HEAD = "7d77764c8e8bf86588661b90975b9dcd4916d2c3"
RECIPE = Path("docs/DevDocs/assets/23b/entry-20261213")
MANIFEST = Path("core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json")
CONTROL = Path("docs/DevDocs/assets/23c/entry-20261214/semantics/sources/control.xiao")
MAX_FILE = 1 << 20
CASES = (
    ("seh-shared", "-fseh-exceptions", []),
    ("sjlj-shared", "-fsjlj-exceptions", []),
    ("dwarf-shared", "-fdwarf-exceptions", []),
    ("seh-static", "-fseh-exceptions", ["-static-libgcc"]),
)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def write(path, payload):
    temp = path.with_suffix(path.suffix + ".tmp")
    temp.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8", newline="\n")
    temp.replace(path)


def git_blob(path):
    return subprocess.check_output(["git", "-C", str(REPO), "show", f"{HEAD}:{path.as_posix()}"], timeout=20)


def verify_checkout():
    argv = ["git", "-C", str(REPO), "-c", "core.safecrlf=false", "diff", "--quiet", HEAD, "--",
            ".cargo", "core/rust", "cli/ts", "stdlib", "package.json", "bun.lock", "tsconfig.json",
            str(RECIPE / "probe-cli.py"), str(RECIPE / "source-files.json"),
            str(RECIPE / "source-identity.json"), str(CONTROL),
            "docs/DevDocs/assets/23c/entry-20261215/r8-revalidate-v2/windows-cli-retry/summary.json"]
    subprocess.run(argv, check=True, timeout=30)
    return subprocess.check_output(["git", "-C", str(REPO), "rev-parse", "HEAD"], text=True, timeout=20).strip()


def verify_source(directory, files):
    assert len(files) == len({row["path"] for row in files}) == 282
    for row in files:
        path = directory / row["path"]
        assert path.stat().st_size == row["bytes"] and sha(path) == row["sha256"], path


def verify_materials(materials):
    for name, digest in materials.items():
        assert sha(Path(name)) == digest, name


def archive(src, dest):
    size = src.stat().st_size
    digest = sha(src)
    if size < MAX_FILE:
        shutil.copyfile(src, dest)
        return {"file": dest.name, "bytes": size, "sha256": digest, "truncated": False}
    with src.open("rb") as stream:
        prefix = stream.read(32 * 1024)
        stream.seek(-32 * 1024, os.SEEK_END)
        tail = stream.read()
    dest.write_bytes(prefix + b"\n--- bounded log: middle omitted ---\n" + tail)
    return {"file": dest.name, "bytes": size, "sha256": digest, "truncated": True}


def run(receipt, streams, records, save, label, argv, cwd, env, limit):
    row = {"argv": list(map(str, argv)), "cwd": str(cwd), "timeout_seconds": limit,
           "exit": None, "timed_out": False}
    assert label not in records, label
    records[label] = row
    save()
    start = time.monotonic()
    paths = {name: streams / f"{label}.{name}" for name in ("stdout", "stderr")}
    with paths["stdout"].open("wb") as out, paths["stderr"].open("wb") as err:
        proc = subprocess.Popen(row["argv"], cwd=cwd, env=env, stdout=out, stderr=err)
        try:
            row["exit"] = proc.wait(timeout=limit)
        except (subprocess.TimeoutExpired, KeyboardInterrupt) as error:
            row["timed_out"] = isinstance(error, subprocess.TimeoutExpired)
            system = Path(os.environ["SystemRoot"]) / "System32/taskkill.exe"
            kill = subprocess.run([system, "/F", "/T", "/PID", str(proc.pid)],
                                  capture_output=True, timeout=20)
            row["tree_termination_exit"] = kill.returncode
            if proc.poll() is None:
                proc.kill()
            row["exit"] = proc.wait(timeout=15)
            if not row["timed_out"]:
                raise
        finally:
            row["seconds"] = round(time.monotonic() - start, 3)
    for name, path in paths.items():
        row[name] = archive(path, receipt / f"{label}.{name}.log")
    save()
    print(label, "exit", row["exit"], "seconds", row["seconds"], flush=True)
    return row


def ok(row):
    return row["exit"] == 0 and not row["timed_out"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("source", "sdk", "work", "receipt"):
        parser.add_argument("--" + key, type=Path, required=True)
    args = parser.parse_args()
    if os.name != "nt":
        parser.error("requires Windows")
    work, receipt = args.work.resolve(), args.receipt.resolve()
    original, sdk = args.source.resolve(strict=True), args.sdk.resolve(strict=True)
    assert not work.is_relative_to(REPO) and not receipt.is_relative_to(work)
    work.mkdir()
    receipt.mkdir(parents=True)
    streams = work / "streams"
    streams.mkdir()
    source = work / "source"
    verified_head = verify_checkout()
    files = json.loads(git_blob(RECIPE / "source-files.json"))
    identity = json.loads(git_blob(RECIPE / "source-identity.json"))
    verify_source(original, files)
    manifest = load(REPO / MANIFEST)
    assert json.loads(git_blob(MANIFEST)) == manifest
    fixed = {row["path"]: row["sha256"] for row in manifest["files"]}
    verify_materials(fixed)
    assert Path(next(row["path"] for row in manifest["files"] if row["role"] == "opt")) == sdk / "bin/opt.exe"
    gcc = sdk / "lib/gcc/x86_64-w64-mingw32/16.2.0"
    sdk_materials = {str(path): sha(path) for path in (
        sdk / "bin/clang++.exe", sdk / "bin/clang.exe", sdk / "bin/llvm-config.exe", sdk / "bin/llvm-readobj.exe",
        sdk / "bin/llvm-nm.exe", sdk / "bin/ld.exe", sdk / "lib/libLLVM-23.dll.a", sdk / "lib/libgcc_s.a",
        sdk / "lib/libstdc++.dll.a", gcc / "libgcc.a", gcc / "libgcc_eh.a",
    )}
    env = dict(os.environ)
    for key in ("CC", "CXX", "CFLAGS", "CXXFLAGS", "LDFLAGS", "CMAKE_TOOLCHAIN_FILE", "INCLUDE", "LIB", "LIBPATH"):
        env.pop(key, None)
    env.update(PATH=str(sdk / "bin") + os.pathsep + env["PATH"], TMP=str(work), TEMP=str(work))
    data = {
        "batch": "23C-WIN-EH", "requested_head": HEAD, "checkout": verified_head, "platform": "Windows x86_64",
        "source_identity": identity, "source_files_verified": len(files), "original_source": str(original),
        "copied_source": str(source), "sdk": str(sdk), "work": str(work), "released": False,
        "source_inventory_sha256": hashlib.sha256(git_blob(RECIPE / "source-files.json")).hexdigest(),
        "workspace_manifest_sha256": sha(REPO / MANIFEST), "manifest_files_verified": len(fixed),
        "manifest_materials": fixed, "candidate_compiler_and_link_materials": sdk_materials,
        "complete": False, "commands": {}, "candidates": {},
    }

    def save():
        write(receipt / "build.json", data)

    def measure(label, argv, cwd=work, limit=30):
        return run(receipt, streams, data["commands"], save, label, argv, cwd, env, limit)

    save()
    try:
        for entry in files:
            path = source / entry["path"]
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(original / entry["path"], path)
        verify_source(source, files)
        config = measure("llvm-config", [sdk / "bin/llvm-config.exe", "--version", "--host-target", "--has-rtti", "--cxxflags"])
        assert ok(config)
        lines = (receipt / config["stdout"]["file"]).read_text(encoding="utf-8").splitlines()
        assert lines[:3] == ["23.1.7", "x86_64-w64-windows-gnu", "YES"], lines
        assert ok(measure("clang-version", [sdk / "bin/clang++.exe", "--version"]))
        assert ok(measure("cmake-version", ["cmake", "--version"]))
        assert ok(measure("ninja-version", ["ninja", "--version"]))
        for label in ("gcc", "stdcxx"):
            library = {"gcc": "libgcc_s_seh-1.dll", "stdcxx": "libstdc++-6.dll"}[label]
            row = measure(f"fixed-{label}-exports", [sdk / "bin/llvm-readobj.exe", "--coff-exports", sdk / "bin" / library])
            assert ok(row)
        fixed_imports = next(row["path"] for row in manifest["files"] if row["role"] == "plugin")
        assert ok(measure("fixed-plugin-pe", [sdk / "bin/llvm-readobj.exe", "--file-headers", "--coff-imports",
                                             "--coff-exports", fixed_imports]))
        for name, flag, link in CASES:
            case = data["candidates"][name] = {
                "compile_options": ["-stdlib=libstdc++", "-frtti", "-fexceptions", flag],
                "link_options": link, "plugin_build": "not_run", "load": "not_run",
            }
            wrapper = work / (name + "-wrapper")
            wrapper.mkdir()
            body = ("cmake_minimum_required(VERSION 3.20)\nproject(eh_candidate C CXX)\n"
                    f'add_subdirectory("{source.as_posix()}" fixed-source)\n'
                    f'target_compile_options(Obfuscator PRIVATE {" ".join(case["compile_options"])})\n')
            if link:
                body += f'target_link_options(Obfuscator PRIVATE {" ".join(link)})\n'
            (wrapper / "CMakeLists.txt").write_text(body, encoding="utf-8")
            (receipt / f"{name}-wrapper.cmake").write_text(body, encoding="utf-8")
            build = work / (name + "-build")
            configured = measure(name + "-configure", ["cmake", "-S", wrapper, "-B", build, "-G", "Ninja",
                f"-DLLVM_DIR={sdk / 'lib/cmake/llvm'}", f"-DCMAKE_C_COMPILER={sdk / 'bin/clang.exe'}",
                f"-DCMAKE_CXX_COMPILER={sdk / 'bin/clang++.exe'}", f"-D_AES_CLANG_EXE={sdk / 'bin/clang.exe'}",
                "-DCMAKE_C_COMPILER_TARGET=x86_64-w64-windows-gnu", "-DCMAKE_CXX_COMPILER_TARGET=x86_64-w64-windows-gnu",
                "-DOBF_ENABLE_RDTSC_STRETCH=OFF", "-DCMAKE_BUILD_TYPE=Release", "-DCMAKE_EXPORT_COMPILE_COMMANDS=ON"],
                limit=120)
            cache = build / "CMakeCache.txt"
            if cache.is_file():
                case["cmake_cache"] = archive(cache, receipt / f"{name}-CMakeCache.txt")
            if not ok(configured):
                case.update(plugin_build="failed", stopped_at="configure")
                save()
                continue

            db = build / "compile_commands.json"
            case["compile_commands"] = archive(db, receipt / f"{name}-compile-commands.json")
            cpp = [row for row in load(db) if Path(row["file"]).suffix == ".cpp"]
            models = re.compile(r"(?<!\S)-f(?:seh|sjlj|dwarf)-exceptions(?!\S)")
            assert len(cpp) == 51 and all(models.findall(row["command"]) == [flag] for row in cpp)
            assert all(all(opt in row["command"].split() for opt in case["compile_options"]) for row in cpp)
            unit = "fixed-source/CMakeFiles/Obfuscator.dir/ObfuscationConfig.cpp.obj"
            case["eh_tu_compile_command"] = next(row["command"] for row in cpp
                                                 if Path(row["file"]).name == "ObfuscationConfig.cpp")
            checked = measure(name + "-eh-tu", ["cmake", "--build", build, "--target", unit, "--verbose", "-j", "2"],
                              limit=180)
            if not ok(checked):
                case.update(plugin_build="failed", stopped_at="compiling_obfuscation_config")
                save()
                continue
            obj = build / unit
            case["eh_tu_object_sha256"] = sha(obj)
            inspected = measure(name + "-eh-tu-symbols", [sdk / "bin/llvm-nm.exe", "--undefined-only", obj])
            assert ok(inspected)
            built = measure(name + "-build", ["cmake", "--build", build, "--target", "Obfuscator", "--verbose", "-j", "2"],
                            limit=900)
            plugin = build / "fixed-source/Obfuscator.dll"
            if not ok(built):
                case.update(plugin_build="failed", stopped_at="full_build", dll_present=plugin.is_file())
                save()
                continue
            pe = measure(name + "-plugin-pe", [sdk / "bin/llvm-readobj.exe", "--file-headers", "--coff-imports",
                                              "--coff-exports", plugin])
            assert ok(pe) and not pe["stdout"]["truncated"]
            raw = (receipt / pe["stdout"]["file"]).read_text(encoding="utf-8")
            assert "IMAGE_FILE_MACHINE_AMD64" in raw and "Name: llvmGetPassPluginInfo" in raw
            build_log = (receipt / built["stdout"]["file"]).read_bytes()
            assert all(option.encode() in build_log for option in link)
            case.update(plugin_build="success", dll=str(plugin), dll_bytes=plugin.stat().st_size, dll_sha256=sha(plugin),
                        pe_imports=re.findall(r"(?m)^  Name: ([^\r\n]+\.dll)\r?$", raw, flags=re.IGNORECASE))
            save()
        assert any(case.get("plugin_build") == "success" for case in data["candidates"].values()), data["candidates"]
        data["complete"] = True
    finally:
        verify_source(source, files)
        verify_source(original, files)
        verify_materials(fixed)
        verify_materials(sdk_materials)
        assert data["workspace_manifest_sha256"] == sha(REPO / MANIFEST)
        data["fixed_inputs_unchanged"] = True
        save()


if __name__ == "__main__":
    main()
