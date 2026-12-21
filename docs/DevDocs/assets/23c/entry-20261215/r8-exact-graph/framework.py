"""Reuse the r8-inputs preparation, capture and verification primitives at the pinned HEAD."""

import builtins
from pathlib import Path
import subprocess
import sys
from types import ModuleType

sys.dont_write_bytecode = True

HEAD = "52202d46c539f40b5ffe29350906fa6437048b2c"
BATCH = "23C-R8-EXACT-GRAPH"
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
ASSET = HERE.relative_to(REPO).as_posix()
PREVIOUS = f"{HERE.parent.relative_to(REPO).as_posix()}/r8-inputs"

FIXTURE_SCRIPT = "cli/graph-runtime.a"
FIXTURE_RUNTIME = "link-root/r8-runtime.a"
FIXTURE_LEAF = "link-root/g-leaf.o"
CHAIN_COUNT_OVER = 31
CHAIN_PATHS = {f"fixture_chain_{index}": f"link-root/d{index}" for index in range(1, CHAIN_COUNT_OVER + 1)}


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
prepare.RUN_PATTERN = r"/root/xiao-r8-exact-graph-[a-f0-9]{8}"
prepare.MARKER = ".r8-exact-graph-owner"
prepare.STRACE_ROOT = "/root/r8-exact-graph-strace-src/strace"
prepare.CAPTURE_SUPPORT = (".gitattributes", "framework.py", "prepare.py", "probe.py", "request-id.ts")
prepare.CLEANUP_PATHS = {name: prepare.MARKER if name == "marker" else path
                         for name, path in prepare.CLEANUP_PATHS.items()
                         if name not in ("fixture_standalone", "fixture_script", "fixture_leaf")} | {
    "fixture_script": FIXTURE_SCRIPT,
    "fixture_runtime": FIXTURE_RUNTIME,
    "fixture_leaf": FIXTURE_LEAF,
    **CHAIN_PATHS,
}

capture = previous_module("probe", prepare=prepare)
checks = previous_module("verify", prepare=prepare, probe=capture)
# One successful CLI call traverses the inventory and graph twice.
capture.MAX_DECODED = checks.MAX_DECODED = 16 * prepare.MAX_EVIDENCE
