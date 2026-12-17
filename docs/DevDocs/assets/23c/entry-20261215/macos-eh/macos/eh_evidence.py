"""Shared file and diagnostic rules for the isolated macOS EH probe."""

import hashlib
import json
from pathlib import Path
import re

if not __debug__:
    raise RuntimeError("EH evidence scripts require Python assertions")

MANIFEST = Path("core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json")
RECIPE = Path("docs/DevDocs/assets/23b/entry-20261213")
SAMPLE = Path("docs/DevDocs/assets/23c/entry-20261214/semantics/sources/control.xiao")
CANDIDATES = {"dwarf": "-fdwarf-exceptions", "sjlj": "-fsjlj-exceptions"}
POLICY = "23c-128x-64MiB-300s-1GiB-v1"
STDOUT = b"0\n0\n1\n1\n"
MAX_FILE = 1 << 20
MAX_TOTAL = 16 << 20
MAX_FILES = 256
TEXT_SUFFIXES = {".cmake", ".json", ".log", ".patch", ".sha256", ".txt"}
EH_SYMBOL = re.compile(
    r"(?:gxx_personality_\w+|gcc_personality_\w+|Unwind_\w+|"
    r"cxa_(?:allocate_exception|free_exception|throw|rethrow|begin_catch|end_catch|get_exception_ptr|current_exception_type))"
)
MISSING_SYMBOL = re.compile(
    r'''(?:undefined symbol:|symbol not found:|symbol not found in (?:the )?flat namespace)\s*['"]?(\w+)''',
    re.IGNORECASE,
)


def load(path):
    return json.loads(path.read_bytes())


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def write(path, data):
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    temporary.replace(path)


def runner_context(env):
    return {
        "sha": env.get("GITHUB_SHA", ""),
        "runner": {"os": env.get("RUNNER_OS"), "arch": env.get("RUNNER_ARCH")},
        "image": {"os": env.get("ImageOS"), "version": env.get("ImageVersion")},
    }


def with_plugin(manifest, plugin):
    return {**manifest, "files": [
        {**entry, "path": plugin["path"], "sha256": plugin["sha256"]} if entry["role"] == "plugin" else entry
        for entry in manifest["files"]
    ]}


def eh_symbol(name):
    return bool(EH_SYMBOL.fullmatch(name.lstrip("_")))


def missing_symbol(stderr, plugin):
    if "Could not load library" in stderr and plugin in stderr:
        match = MISSING_SYMBOL.search(stderr)
        if match:
            return match[1]
    return None


def is_eh_rejection(row, opt, stderr, plugin):
    missing = missing_symbol(stderr, plugin["path"])
    return (
        row["exit"] == 2 and row["code"] in {"X11-CLI-OBF-004", "X11-CLI-OBF-005"}
        and row["stage"] == "obfuscation" and opt["exit"] not in (0, None)
        and not row["timed_out"] and not opt["timed_out"]
        and missing is not None and eh_symbol(missing)
        and missing.lstrip("_") in {symbol.lstrip("_") for symbol in plugin["undefined_eh_symbols"]}
    )


def cache_snapshot(work):
    cache = work / ".xiao-cache/xiao.obfuscation.v1"
    return {path.relative_to(cache).as_posix(): sha(path) for path in sorted(cache.rglob("*")) if path.is_file()}


def private_name(path):
    name = path.name.lower()
    return (
        any(token in name for token in ("server-key", "untrusted-key", "private-key"))
        or name in {"id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"}
        or path.suffix.lower() in {".pk8", ".key", ".p12", ".pfx", ".ppk"}
    )


def private_material(path, data):
    return private_name(path) or b"PRIVATE KEY-----" in data or b"openssh-key-v1\x00" in data


def text_evidence_error(path, data):
    if private_material(path, data):
        return "private-material"
    if path.suffix not in TEXT_SUFFIXES or b"\x00" in data:
        return "unsupported-evidence-format"
    try:
        data.decode("utf-8")
    except UnicodeDecodeError:
        return "invalid-utf8"
    return None
