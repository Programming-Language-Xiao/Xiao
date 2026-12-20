"""Reuse the r8-inputs preparation, capture and verification primitives at the pinned HEAD."""

import builtins
from pathlib import Path
import subprocess
import sys
from types import ModuleType

sys.dont_write_bytecode = True

HEAD = "9676ecabfdf0133a0c97bb75d04c7fce136f3b15"
BATCH = "23C-R8-EXACT512"
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
ASSET = HERE.relative_to(REPO).as_posix()
PREVIOUS = f"{HERE.parent.relative_to(REPO).as_posix()}/r8-inputs"


def previous_module(name, **dependencies):
    path = f"{PREVIOUS}/{name}.py"
    raw = subprocess.run(["git", "-C", str(REPO), "show", f"{HEAD}:{path}"],
                         check=True, capture_output=True, timeout=180).stdout

    def load_dependency(module, *args):
        if module in dependencies:
            return dependencies[module]
        return builtins.__import__(module, *args)

    module = ModuleType(name)
    module.__file__ = str(REPO / path)
    module.__dict__["__builtins__"] = vars(builtins) | {"__import__": load_dependency}
    exec(compile(raw, module.__file__, "exec"), vars(module))
    return module


prepare = previous_module("prepare")
previous_head = prepare.HEAD
prepare.BATCH = BATCH
prepare.HEAD = HEAD
prepare.HERE = HERE
prepare.ASSET_PATH = ASSET
prepare.ARCHIVE_ARGS = tuple(HEAD if arg == previous_head else arg for arg in prepare.ARCHIVE_ARGS)
prepare.RUN_PATTERN = r"/root/xiao-r8-exact512-[a-f0-9]{8}"
prepare.MARKER = ".r8-exact512-owner"
prepare.STRACE_ROOT = "/root/r8-exact512-strace"
prepare.CAPTURE_SUPPORT = (".gitattributes", "framework.py", "prepare.py", "probe.py", "request-id.ts")
prepare.CLEANUP_PATHS = {name: prepare.MARKER if name == "marker" else path
                         for name, path in prepare.CLEANUP_PATHS.items() if not name.startswith("fixture_")} | {
    "fixture_script": "cli/exact-runtime.a",
    "runtime_copy": "link-root/r8-runtime.a",
    "fixture_leaf": "link-root/r8-padding.o",
    "fixture_prefix": "scratch/padding.o",
    "fixture_fla": "cli/fla-over.o",
    "cli_source": "cli-source",
}

capture = previous_module("probe", prepare=prepare)
checks = previous_module("verify", prepare=prepare, probe=capture)
# One successful CLI call traverses both the inventory and the graph twice.
capture.MAX_DECODED = checks.MAX_DECODED = 16 * prepare.MAX_EVIDENCE
