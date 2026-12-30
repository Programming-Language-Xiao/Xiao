"""Manual 25 macOS evidence runner; no product or baseline comparison normalization."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

ABI126_BASELINE_REVISION = "43d7b8f640c4f2abae61cb39af2075f972d72698"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--llvm-bin", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    work = out.parent / "label-fhook-work"
    work.mkdir(exist_ok=False)
    env = os.environ.copy()
    env.pop("XIAO_25_CAPTURE_NATIVE", None)
    env.update(CARGO_BUILD_JOBS="2", RUSTUP_TOOLCHAIN="1.96.0")
    results = {}

    def run(name, command, cwd=root, extra=None):
        with (out / (name + ".log")).open("w") as log:
            log.write(repr(command) + "\n")
            log.flush()
            result = subprocess.run(command, cwd=cwd, env=env | (extra or {}), stdout=log, stderr=subprocess.STDOUT, check=False)
        results[name] = {"exit": result.returncode, "status": "passed" if result.returncode == 0 else "failed"}
        return result.returncode == 0

    def cargo(*parts):
        return ["cargo", *parts, "--manifest-path", "core/rust/Cargo.toml", "-j", "2"]

    def archive_source(revision, folder, harness):
        checkout = work / folder
        checkout.mkdir()
        with tempfile.TemporaryFile(dir=work) as archive:
            subprocess.run(["git", "archive", revision], cwd=root, stdout=archive, check=True)
            archive.seek(0)
            with tarfile.open(fileobj=archive) as bundle:
                bundle.extractall(checkout, filter="data")
        shutil.copyfile(root / harness, checkout / "core/rust/crates/xiao-driver/tests/label_fhook_capture.rs")
        return checkout

    try:
        run("versions", ["rustc", "-vV"])
        run("old-revision", ["git", "rev-parse", "91fb71a4"])
        run("abi126-revision", ["git", "rev-parse", ABI126_BASELINE_REVISION])
        run("current-revision", ["git", "rev-parse", "HEAD"])
        abi126 = archive_source(
            ABI126_BASELINE_REVISION, "abi126",
            "docs/DevDocs/assets/25-label-fhook/entry-20261230/b1-baseline-abi126/capture.rs",
        )
        baseline = work / "macos-baseline"
        native = work / "macos-native-baseline"
        env["XIAO_25_MACOS_BASELINE_DIR"] = str(baseline)
        env["XIAO_25_MACOS_NATIVE_BASELINE_DIR"] = str(native)
        env["CARGO_TARGET_DIR"] = str(work / "current-target")
        captured = run(
            "abi126-capture",
            cargo("test", "--locked", "-p", "xiao-driver", "--test", "label_fhook_capture") + ["--", "--exact", "capture_abi_baseline"],
            abi126,
            {"CARGO_TARGET_DIR": str(work / "abi126-target"), "XIAO_ABI126_CAPTURE_OUT": str(baseline)},
        )
        run("frontend-vm-bytecode", cargo("test", "-p", "xiao-syntax", "-p", "xiao-types", "-p", "xiao-i18n", "-p", "xiao-bytecode", "-p", "xiao-vm"))
        run("driver-vm-archive", cargo("test", "-p", "xiao-driver", "--test", "label_fhook_vm", "--test", "type_directives"))
        if captured:
            run("baseline", cargo("test", "-p", "xiao-driver", "--test", "label_fhook_baseline"))
            run("baseline-repeat", cargo("test", "-p", "xiao-driver", "--test", "label_fhook_baseline"))
        else:
            results["baseline"] = {"status": "not_run", "reason": "ABI 1.26 capture failed"}
        tools = {"XIAO_CLANG": "clang", "XIAO_LLVM_AS": "llvm-as", "XIAO_LLC": "llc", "XIAO_OPT": "opt"}
        missing = [name for name in tools.values() if not (args.llvm_bin / name).is_file()]
        if missing:
            results["native"] = {"status": "not_run", "reason": "missing LLVM tools: " + repr(missing)}
        else:
            env.update({key: str(args.llvm_bin / value) for key, value in tools.items()})
            for key in tools:
                run(key.lower() + "-version", [env[key], "--version"])
            built = run("runtime", cargo("build", "--release", "-p", "xiao-runtime"))
            env["XIAO_RUNTIME_LIBRARY"] = str(work / "current-target/release/libxiao_runtime.a")
            if built:
                for test in ["native_hooks_execution", "native_module_hooks", "native_inline_and_overflow", "native_call_transparency"]:
                    run(test, cargo("test", "-p", "xiao-driver", "--test", "label_fhook_native") + ["--", "--ignored", "--exact", test, "--nocapture", "--test-threads=1"])
                # Old native capture may fail due to baseline backend/toolchain limitations;
                # report failure instead of generating a new baseline with current code.
                old = archive_source(
                    "91fb71a4", "old",
                    "docs/DevDocs/assets/25-label-fhook/entry-20261216/25-3-capture.rs",
                )
                old_env = {"CARGO_TARGET_DIR": str(work / "old-target")}
                if run("old-native-capture", cargo("test", "-p", "xiao-driver", "--test", "label_fhook_capture") + ["--", "--ignored", "--exact", "capture_old_native"], old, old_env):
                    run("native_default_off_baseline", cargo("test", "-p", "xiao-driver", "--test", "label_fhook_native") + ["--", "--ignored", "--exact", "native_default_off_baseline", "--nocapture"])
            else:
                results["native"] = {"status": "not_run", "reason": "Runtime build failed"}
        results["baseline_sha256"] = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in baseline.glob("*.*") if p.is_file()}
        results["native_baseline_sha256"] = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in native.glob("*") if p.is_file() and p.suffix in (".ll", ".identity")}
    except Exception as error:
        results["runner"] = {"status": "failed", "reason": repr(error)}
        raise
    finally:
        (out / "summary.json").write_text(json.dumps(results, indent=2), encoding="utf-8")
        # Upload only bounded evidence, never targets, executables or generated LLVM IR.
        for path in out.glob("*.log"):
            if path.stat().st_size > 1024 * 1024:
                path.write_bytes(path.read_bytes()[-1024 * 1024:])
    return 1 if any(isinstance(v, dict) and v.get("status") in ("failed", "not_run") for v in results.values()) else 0


if __name__ == "__main__":
    raise SystemExit(main())
