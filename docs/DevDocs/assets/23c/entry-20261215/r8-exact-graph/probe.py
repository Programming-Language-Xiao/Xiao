"""Collect real Bun CLI evidence for the exact R8 link-script graph boundaries."""

import argparse
import base64
import gzip
import io
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile

from framework import ASSET, BATCH, HEAD, HERE, REPO, capture as common, checks, prepare

CASES = (
    "baseline-miss",
    "baseline-hit",
    "exact-4096-nodes",
    "exact-4096-nodes-hit",
    "exact-32-depth",
    "exact-32-depth-hit",
    "exact-16384-tokens",
    "exact-16384-tokens-hit",
    "over-nodes-4097",
    "over-depth-33",
    "over-tokens-16385",
)
EXACT = ("exact-4096-nodes", "exact-32-depth", "exact-16384-tokens")
EXACT_HITS = tuple(case + "-hit" for case in EXACT)
OVER = ("over-nodes-4097", "over-depth-33", "over-tokens-16385")
TRACED = ("exact-4096-nodes", "exact-32-depth", "exact-32-depth-hit",
          "exact-16384-tokens", "over-nodes-4097", "over-depth-33", "over-tokens-16385")
STREAMS = ("stdout.log", "stderr.log", "run.stdout.log", "run.stderr.log")
SOURCE_FILES = (
    *common.SOURCE_FILES,
    "core/rust/crates/xiao-codegen-llvm/src/toolchain.rs",
    "core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_plan.rs",
)
RUNTIME_NAME = "r8-runtime.a"
LEAF_NAME = "g-leaf.o"
SCRIPT_REL = prepare.CLEANUP_PATHS["fixture_script"]
RUNTIME_REL = prepare.CLEANUP_PATHS["fixture_runtime"]
LEAF_REL = prepare.CLEANUP_PATHS["fixture_leaf"]
NODES_LEAF_REFS = 4082
NODES_OVER_LEAF_REFS = 4083
TOKENS_LEAF_REFS = 4080
TOKENS_GROUPS = 4100
TOKENS_OVER_LEAF_REFS = 4081
DEPTH_ALLOWED_CHAIN = 30
DEPTH_OVER_CHAIN = 31
ASSEMBLY = b'.section .note.GNU-stack,"",@progbits\n'
PRELOAD = f"{ASSET}/request-id.ts"
REQUEST_ENV = "XIAO_R8_EXACT_GRAPH_REQUEST_ID"
CLI_ARCHIVE = (*prepare.ARCHIVE_ARGS[:-3], "cli/ts", "package.json", "bun.lock")
CLI_PACKAGES = {
    "ansi-regex": "6.3.0", "emoji-regex": "10.6.0", "get-east-asian-width": "1.7.0",
    "string-width": "7.2.0", "strip-ansi": "7.2.0",
}
TRACE_SYSCALLS = "execve,read"
NOT_RUN = {
    "windows_macos_cli": "CLI measurements require the isolated WSL Linux candidate.",
    "rss_hard_limit": "Periodic sampling measures a peak lower bound.",
}
SCHEMA = 2

require = prepare.require
sha = prepare.sha
put = common.put
json_bytes = prepare.json_bytes


def nodes_script(leaf_refs):
    return ("INPUT ( " + " ".join([RUNTIME_NAME] + [LEAF_NAME] * leaf_refs) + " )\n").encode()


def tokens_script(leaf_refs, groups):
    return ("INPUT ( " + "AS_NEEDED ( ) " * groups + RUNTIME_NAME + " "
            + " ".join([LEAF_NAME] * leaf_refs) + " )\n").encode()


def depth_root_script():
    return f"INPUT ( {RUNTIME_NAME} d1 )\n".encode()


def depth_chain(count):
    rows = {}
    for index in range(1, count + 1):
        target = f"d{index + 1}" if index < count else LEAF_NAME
        rows[f"d{index}"] = f"INPUT ( {target} )\n".encode()
    return rows


def fixture_scripts():
    scripts = {
        "nodes": nodes_script(NODES_LEAF_REFS),
        "nodes-over": nodes_script(NODES_OVER_LEAF_REFS),
        "tokens": tokens_script(TOKENS_LEAF_REFS, TOKENS_GROUPS),
        "tokens-over": tokens_script(TOKENS_OVER_LEAF_REFS, TOKENS_GROUPS),
        "depth-root": depth_root_script(),
        "depth-over-root": depth_root_script(),
    }
    scripts.update({f"depth-{name}": data for name, data in depth_chain(DEPTH_ALLOWED_CHAIN).items()})
    scripts.update({f"depth-over-{name}": data for name, data in depth_chain(DEPTH_OVER_CHAIN).items()})
    return scripts


def script_for_case(case):
    base = case[:-4] if case.endswith("-hit") else case
    scripts = fixture_scripts()
    if base == "exact-4096-nodes":
        return scripts["nodes"], {}
    if base == "exact-32-depth":
        return scripts["depth-root"], {f"d{i}": scripts[f"depth-{f'd{i}'}"]
                                      for i in range(1, DEPTH_ALLOWED_CHAIN + 1)}
    if base == "exact-16384-tokens":
        return scripts["tokens"], {}
    if base == "over-nodes-4097":
        return scripts["nodes-over"], {}
    if base == "over-depth-33":
        return scripts["depth-over-root"], {f"d{i}": scripts[f"depth-over-{f'd{i}'}"]
                                           for i in range(1, DEPTH_OVER_CHAIN + 1)}
    if base == "over-tokens-16385":
        return scripts["tokens-over"], {}
    return None, {}


def base_case(case):
    if case == "baseline-hit":
        return "baseline-hit"
    return case[:-4] if case.endswith("-hit") else case


def case_group(case):
    base = base_case(case)
    if base.startswith("baseline-"):
        return "baseline"
    if base == "exact-4096-nodes":
        return "nodes"
    if base == "exact-32-depth":
        return "depth"
    if base == "exact-16384-tokens":
        return "tokens"
    return None


def script_token_count(text):
    """Independent mirror of the bounded linker-script tokenizer."""
    tokens = []
    rest = text
    while rest:
        rest = rest.lstrip()
        if not rest:
            break
        if rest.startswith("/*"):
            end = rest.find("*/", 2)
            require(end >= 0, "unterminated script comment")
            rest = rest[end + 2:]
            continue
        if rest[0] in "()":
            end = 1
        else:
            end = len(rest)
            for index, char in enumerate(rest):
                if char.isspace() or char in "()":
                    end = index
                    break
        tokens.append(rest[:end])
        rest = rest[end:]
    return tokens


def script_references_of(tokens):
    return [token for token in tokens
            if token not in ("INPUT", "GROUP", "AS_NEEDED", "(", ")")]


def case_spec(case):
    root, chain = script_for_case(case)
    if root is None:
        return {"root": None, "chain": {}, "chain_count": 0, "leaf_refs": 0, "groups": 0,
                "script_tokens": 0, "script_references": 0, "text_bytes": 0,
                "chain_tokens": 0, "chain_bytes": 0, "chain_references": 0}
    tokens = script_token_count(root.decode())
    refs = len(script_references_of(tokens))
    groups = tokens.count("AS_NEEDED")
    leaf_refs = sum(1 for token in script_references_of(tokens) if token == LEAF_NAME)
    if chain:
        ordered = [chain[name] for name in sorted(chain, key=lambda item: int(item[1:]))]
        chain_tokens = sum(len(script_token_count(item.decode())) for item in ordered)
        chain_bytes = sum(map(len, ordered))
        chain_refs = sum(len(script_references_of(script_token_count(item.decode()))) for item in ordered)
        leaf_refs += sum(1 for item in ordered for token in script_references_of(script_token_count(item.decode()))
                         if token == LEAF_NAME)
    else:
        chain_tokens = chain_bytes = chain_refs = 0
    return {"root": root, "chain": chain, "chain_count": len(chain), "leaf_refs": leaf_refs,
            "groups": groups, "script_tokens": len(tokens), "script_references": refs,
            "text_bytes": len(root), "chain_tokens": chain_tokens, "chain_bytes": chain_bytes,
            "chain_references": chain_refs}


def cli_snapshot(run=None):
    raw = prepare.git(*CLI_ARCHIVE)
    with tarfile.open(fileobj=io.BytesIO(raw), mode="r:") as archive:
        members = archive.getmembers()
        require(len({member.name for member in members}) == len(members), "duplicate CLI archive path")
        require(all(member.isdir() or member.isfile() for member in members), "non-file CLI archive member")
        files = {member.name: archive.extractfile(member).read() for member in members if member.isfile()}
        require(prepare.CLI in files and all(b"\r" not in value for name, value in files.items()
                if Path(name).suffix in (".ts", ".json", ".xiao", ".lock")), "CLI archive is not canonical LF")
        if run is not None:
            destination = run / "cli-source"
            archive.extractall(destination, filter="data")
            preload = destination / PRELOAD
            preload.parent.mkdir(parents=True)
            preload.write_bytes((HERE / "request-id.ts").read_bytes())
            require(all((destination / name).read_bytes() == value for name, value in files.items()),
                    "CLI snapshot differs from Git")
    return {"argv": list(CLI_ARCHIVE), "sha256": sha(raw), "bytes": len(raw),
            "files": len(files), "entry_sha256": sha(files[prepare.CLI]), "line_endings": "LF"}


def package_tree(path):
    entries = {}
    for child in sorted(path.rglob("*")):
        require(not child.is_symlink() and (child.is_file() or child.is_dir()), "unexpected CLI dependency entry")
        if child.is_file():
            entries[child.relative_to(path).as_posix()] = child.read_bytes()
    return {"files": len(entries), "bytes": sum(map(len, entries.values())),
            "sha256": sha(common.rust_json({name: sha(raw) for name, raw in entries.items()}))}


def cli_dependencies(run=None):
    lock = prepare.repo_blob("bun.lock")
    found = {}
    for name, version in CLI_PACKAGES.items():
        require(f'"{name}@{version}"'.encode() in lock, "package version differs from pinned Bun lock")
        relative = f"node_modules/.bun/{name}@{version}/node_modules/{name}"
        source = REPO / relative
        package = prepare.unique_json((source / "package.json").read_bytes())
        require((package["name"], package["version"]) == (name, version), "installed CLI package differs")
        row = package_tree(source)
        if run is not None:
            target = run / "cli-source/node_modules" / name
            shutil.copytree(source, target)
            require(package_tree(target) == row, "copied CLI dependency differs")
        found[name] = row | {"origin": relative, "version": version}
    return found


def encode_gz(data):
    compressed = gzip.compress(data, compresslevel=9, mtime=0)
    return base64.b64encode(compressed) + b"\n"


def fixture_archive():
    scripts = fixture_scripts()
    payload = common.rust_json({name: value.decode() for name, value in scripts.items()}) + b"\n"
    require(len(payload) < prepare.MAX_EVIDENCE, "fixture script archive exceeds evidence limit")
    return payload, encode_gz(payload), scripts


def fixture_paths(run, case):
    root, chain = script_for_case(case)
    if root is None:
        return []
    paths = [f"{run}/{SCRIPT_REL}", f"{run}/{RUNTIME_REL}", f"{run}/{LEAF_REL}"]
    paths.extend(f"{run}/link-root/{name}" for name in sorted(chain, key=lambda item: int(item[1:])))
    return paths


def script_key_for_path(case, path):
    name = Path(path).name
    if name == Path(SCRIPT_REL).name:
        return {"exact-4096-nodes": "nodes", "exact-4096-nodes-hit": "nodes",
                "exact-32-depth": "depth-root", "exact-32-depth-hit": "depth-root",
                "exact-16384-tokens": "tokens", "exact-16384-tokens-hit": "tokens",
                "over-nodes-4097": "nodes-over", "over-depth-33": "depth-over-root",
                "over-tokens-16385": "tokens-over"}[case]
    if name.startswith("d") and name[1:].isdigit():
        return f"depth-over-{name}" if base_case(case) == "over-depth-33" else f"depth-{name}"
    return None


def fixture_state(run, case, prefix):
    scripts = fixture_scripts()
    rows = []
    for raw_path in fixture_paths(run, case):
        path = Path(raw_path)
        state = common.file_state(path)
        require(state["mode"] == 0o444, f"fixture mode differs: {path}")
        allocated = path.stat().st_blocks * 512
        if path.name == LEAF_NAME:
            require(path.read_bytes() == prefix and allocated == 4096, "leaf fixture bytes or allocation differ")
        elif path.name == RUNTIME_NAME:
            require(state["sha256"] == prepare.file_sha(prepare.RUNTIME), "runtime copy differs from fixed Runtime")
        else:
            key = script_key_for_path(case, path)
            require(key is not None and scripts[key] == path.read_bytes(), f"script fixture bytes differ: {path}")
        rows.append(state | {"path": str(path), "allocated_bytes": allocated})
    return rows


def create_case_fixtures(run, case, scripts):
    root, chain = script_for_case(case)
    if root is None:
        return
    script = Path(f"{run}/{SCRIPT_REL}")
    with script.open("xb") as stream:
        stream.write(root)
        stream.flush()
        os.fsync(stream.fileno())
    script.chmod(0o444)
    for name in sorted(chain, key=lambda item: int(item[1:])):
        path = Path(f"{run}/link-root/{name}")
        with path.open("xb") as stream:
            stream.write(chain[name])
            stream.flush()
            os.fsync(stream.fileno())
        path.chmod(0o444)


def remove_case_fixtures(run, case):
    root, chain = script_for_case(case)
    if root is None:
        return
    Path(f"{run}/{SCRIPT_REL}").unlink(missing_ok=True)
    for name in chain:
        Path(f"{run}/link-root/{name}").unlink(missing_ok=True)


def install_persistent(run, prefix):
    runtime = Path(f"{run}/{RUNTIME_REL}")
    shutil.copyfile(prepare.RUNTIME, runtime)
    runtime.chmod(0o444)
    require(prepare.file_sha(runtime) == prepare.file_sha(prepare.RUNTIME), "Runtime copy differs from fixed Runtime")
    leaf = Path(f"{run}/{LEAF_REL}")
    with leaf.open("xb") as stream:
        stream.write(prefix)
        stream.flush()
        os.fsync(stream.fileno())
    leaf.chmod(0o444)
    require(leaf.read_bytes() == prefix, "leaf fixture bytes differ")


def remove_persistent(run):
    for rel in (RUNTIME_REL, LEAF_REL):
        Path(f"{run}/{rel}").unlink(missing_ok=True)


def trace_filters(run, case, manifest):
    """Core, Runtime/leaf/script fixtures and the fixed startup/native paths."""
    root, chain = script_for_case(case)
    if root is None:
        return []
    filters = [common.core_path(run), f"{run}/{SCRIPT_REL}", f"{run}/{RUNTIME_REL}", f"{run}/{LEAF_REL}"]
    filters.extend(f"{run}/link-root/{name}" for name in sorted(chain, key=lambda item: int(item[1:])))
    filters.extend(f"{run}/link-root/{name}" for name in sorted(prepare.NATIVE_INPUTS))
    filters.extend(manifest["link_inputs_before"] + manifest["link_inputs_after"])
    if base_case(case) not in OVER:
        linker = next(row["path"] for row in manifest["files"] if row["role"] == "linker")
        filters.append(linker)
    require(len(filters) == len(set(filters)), "duplicate trace filter path")
    return filters


def case_command(run, case, manifest):
    work = f"{run}/cli"
    argv = [prepare.BUN, "--preload", f"{run}/cli-source/{PRELOAD}",
            f"{run}/cli-source/{prepare.CLI}", *common.BUILD_ARGS]
    runtime = prepare.RUNTIME
    if base_case(case) not in ("baseline-miss", "baseline-hit"):
        runtime = f"{run}/{SCRIPT_REL}"
    paths = []
    launched = argv
    if case in TRACED:
        paths = trace_filters(run, case, manifest)
        filters = [arg for path in paths for arg in ("-P", path)]
        launched = [*common.tracer(run), "-ff", "-qq", "-ttt", "-T", "-s", "0", "-y",
                    "-e", f"trace={TRACE_SYSCALLS}", "-e", "signal=none", *filters,
                    "-o", f"{run}/scratch/{case}.trace", *argv]
    env = common.tool_environment(run, manifest) | {
        REQUEST_ENV: common.request_id(run, case), "XIAO_RUNTIME_LIBRARY": runtime,
    }
    return argv, launched, env, paths


def read_publication(run, receipt, group, publication, storage):
    output = (run / "cli/sub-iterator").read_bytes()
    identity = common.embedded(output)
    key = sha(identity)
    cache = run / "cli/.xiao-cache" / common.DOMAIN / key
    record = (cache / "success.json").read_bytes()
    require((cache / "artifact").read_bytes() == output and publication["identity_sha256"] == key,
            "published ELF, response and cached ELF differ")
    require(prepare.unique_json(record)["exe_sha256"] == sha(output), "success record ELF hash differs")
    for suffix, data in (("identity", identity + b"\n"), ("success", record + b"\n")):
        name = f"{group}.{suffix}.json.gz.b64"
        if name in storage:
            require(storage[name][1] == data, "identity or success record changed on a hit")
            require(storage[name][0] == encode_gz(data), "compressed identity record is not deterministic")
        else:
            encoded = encode_gz(data)
            put(receipt, name, encoded)
            storage[name] = (encoded, data)
    return {"bytes": len(output), "sha256": sha(output), "identity_sha256": key,
            "gzip_base64_bytes": len(common.encoded(output))}


def identity_stats(identity):
    links = identity["runtime_link_inputs"]
    require(len(links["archives"]) == 1, "expected one Runtime archive/script root")

    def walk(node, depth):
        children = node["references"]
        docs, edges, deepest = 1, len(children), depth
        for child in children:
            sub_docs, sub_edges, sub_deep = walk(child, depth + 1)
            docs += sub_docs
            edges += sub_edges
            deepest = max(deepest, sub_deep)
        return docs, edges, deepest

    docs, edges, deepest = walk(links["archives"][0], 1)
    nodes = docs + len(links["native"]) + len(links["before"]) + len(links["after"])
    return {"archive_documents": docs, "archive_edges": edges, "graph_nodes": nodes,
            "graph_depth": deepest, "native_inputs": len(links["native"]),
            "before_inputs": len(links["before"]), "after_inputs": len(links["after"])}


def case_witness(case, identity, spec):
    base = base_case(case)
    tokens = script_token_count(spec["root"].decode()) if spec["root"] is not None else []
    text_refs = len(script_references_of(tokens))
    witness = {
        "script_tokens": len(tokens), "script_text_bytes": spec["text_bytes"],
        "script_references": text_refs, "empty_as_needed_groups": spec["groups"],
        "chain_scripts": spec["chain_count"], "chain_tokens": spec["chain_tokens"],
        "chain_text_bytes": spec["chain_bytes"], "total_script_tokens": len(tokens) + spec["chain_tokens"],
        "total_script_text_bytes": spec["text_bytes"] + spec["chain_bytes"],
        "total_script_references": text_refs + spec["chain_references"],
        "leaf_references": spec["leaf_refs"],
        "allowed_nodes": 4096, "allowed_depth_layers": 32, "allowed_tokens": 16384,
        "allowed_references": 4096, "allowed_text_bytes": 1024 * 1024,
    }
    if identity is not None:
        stats = identity_stats(identity)
        require(stats["archive_edges"] == witness["total_script_references"],
                f"{case}: identity edge count differs from script")
        witness.update(stats | {"measured_from": "published_identity"})
    else:
        witness.update({"measured_from": "fixture_script_and_rejection"})
    if base == "exact-4096-nodes":
        require(witness["script_tokens"] == 4086 and text_refs == 4083 and spec["leaf_refs"] == 4082
                and witness["total_script_references"] == 4083
                and witness["graph_nodes"] == 4096 and witness["graph_depth"] == 2,
                "exact-4096-nodes witness differs")
    if base == "exact-32-depth":
        require(witness["script_tokens"] == 5 and witness["total_script_tokens"] == 125
                and witness["total_script_references"] == 32 and spec["leaf_refs"] == 1
                and witness["graph_nodes"] == 45 and witness["graph_depth"] == 32
                and witness["archive_documents"] == 33 and witness["archive_edges"] == 32,
                "exact-32-depth witness differs")
        witness["script_layers"] = 31
        witness["leaf_layer"] = 32
    if base == "exact-16384-tokens":
        require(witness["script_tokens"] == 16384 and text_refs == 4081 and spec["leaf_refs"] == 4080
                and witness["total_script_references"] == 4081
                and witness["graph_nodes"] == 4094 and witness["graph_depth"] == 2,
                "exact-16384-tokens witness differs")
    if base == "over-nodes-4097":
        require(witness["script_tokens"] == 4087 and text_refs == 4084
                and 13 + text_refs == 4097, "over-nodes witness differs")
        witness["attempted_nodes"] = 13 + text_refs
    if base == "over-depth-33":
        require(spec["chain_count"] == 31 and witness["script_tokens"] == 5
                and text_refs == 2 and witness["total_script_tokens"] == 129
                and witness["total_script_references"] == 33 and spec["leaf_refs"] == 1,
                "over-depth witness differs")
        witness.update({"script_layers": 32, "attempted_depth_layer": 33})
    if base == "over-tokens-16385":
        require(witness["script_tokens"] == 16385 and text_refs == 4082 and spec["leaf_refs"] == 4081,
                "over-tokens witness differs")
    return witness


EXPECTED_ERRORS = {
    "over-nodes-4097": ("X11-CLI-OBF-007", "identity-resource-budget"),
    "over-depth-33": ("X11-CLI-OBF-003", "link-script-depth"),
    "over-tokens-16385": ("X11-CLI-OBF-007", "link-script-token-budget"),
}


def run_case(run, case, receipt, manifest, prefix, core, storage):
    work, scratch = run / "cli", run / "scratch"
    argv, launched, env, filters = case_command(run, case, manifest)
    fixtures = fixture_state(run, case, prefix)
    spec = case_spec(case)
    before = common.snapshot(work, scratch)
    print(f"Running {case} through Bun", flush=True)
    exit_code, out, err, timing = common.measured_cli(launched, work, env, scratch, core["path"], bool(filters))
    for suffix, data in zip(STREAMS, (out, err)):
        put(receipt, f"{case}.{suffix}", data)
    response = prepare.unique_json(out)
    require(response["request_id"] == common.request_id(run, case) and response["exit_code"] == exit_code,
            f"{case}: CLI response is not bound to the actual exit and request")
    error = response.get("error", {})
    print(f"{case}: exit {exit_code} / {error.get('code')} / {error.get('phase')} "
          f"in {timing['elapsed_ns'] / 10**9:.3f} s", flush=True)
    trace = None
    if filters:
        data, trace = common.collect_trace(scratch, case)
        put(receipt, f"{case}.trace.gz.b64", data)
    after = common.snapshot(work, scratch)
    after_fixtures = fixture_state(run, case, prefix)
    require(fixtures == after_fixtures, f"{case}: fixtures changed during the build")
    identity = None
    observed, cache_hit = None, None
    if not exit_code:
        require(base_case(case) not in OVER, f"{case}: over-limit case unexpectedly succeeded")
        publication = prepare.unique_json(response["value"]["value"])
        cache_hit = publication["cache_hit"]
        group = case_group(case)
        require(group is not None, f"{case}: unknown publication group")
        observed = read_publication(run, receipt, group, publication, storage)
        output = (run / "cli/sub-iterator").read_bytes()
        identity = prepare.unique_json(common.embedded(output))
    else:
        require(base_case(case) in OVER, f"{case}: allowed-side case failed")
        require((exit_code, error.get("code"), error.get("phase")) ==
                (2, *EXPECTED_ERRORS[base_case(case)]), f"{case}: rejection differs: {response}")
        require(before == after, f"{case}: failed build changed the prior EXE or cache")
    result, execution = prepare.run_logged([f"{work}/sub-iterator"], work, prepare.command_env(run), 15)
    require((result.returncode, result.stdout, result.stderr) == (0, b"1\n", b""), f"{case}: prior/current ELF failed")
    for suffix, data in zip(STREAMS[2:], (result.stdout, result.stderr)):
        put(receipt, f"{case}.{suffix}", data)
    witness = case_witness(case, identity, spec)
    return {
        "case": case, "argv": argv, "launched_argv": launched, "cwd": str(work), "env": env,
        "request_id": response["request_id"], "exit": exit_code, "code": error.get("code"),
        "stage": error.get("phase"), "cache_hit": cache_hit, "traced": bool(filters), "trace": trace,
        "stdout": out.decode(), "stderr": err.decode(), **timing, "before": before, "after": after,
        "fixtures_before": fixtures, "fixtures_after": after_fixtures, "publication": observed,
        "witness": witness,
        "run": execution | {"stdout_hex": result.stdout.hex(), "stderr_hex": result.stderr.hex()},
    }


def collect(run, receipt):
    prepare.check_checkout()
    work, scratch = run / "cli", run / "scratch"
    require(not any(work.iterdir()) and not any((parent / "config.xiao").exists()
            for parent in (work, *work.parents)), "initial work directory or ambient configuration differs")
    prep, candidate = common.verify_build_on_disk(run)
    manifest = prepare.unique_json(candidate)
    put(receipt, "candidate-linux.json", candidate)
    put(receipt, "cargo.log", (scratch / "cargo.log").read_bytes())
    cli_archive = cli_snapshot(run)
    dependencies = cli_dependencies(run)
    source = prepare.repo_blob(prepare.SOURCE)
    require(source.endswith(b"\n") and b"\r" not in source, "Xiao source is not LF")
    source_file = work / "sub-iterator.xiao"
    source_file.write_bytes(source)
    fixed = common.materials(manifest)
    smoke = common.warmup(run, manifest)
    env = common.tool_environment(run, manifest)
    clang = next(row["path"] for row in manifest["files"] if row["role"] == "clang")
    (scratch / "leaf.s").write_bytes(ASSEMBLY)
    argv = [clang, "-target", prepare.RUST_TARGET, "-c", "-x", "assembler", "leaf.s", "-o", "leaf.o"]
    result, leaf_build = prepare.run_logged(argv, scratch, env, common.WARMUP_TIMEOUT)
    require((result.returncode, result.stdout, result.stderr) == (0, b"", b""), "leaf object compile failed")
    prefix = (scratch / "leaf.o").read_bytes()
    require(prepare.elf_x64(prefix) and len(prefix) < 4096, "expected a minimal x86_64 ELF leaf object")
    put(receipt, "leaf-prefix.o.b64", base64.b64encode(prefix) + b"\n")
    for name in ("leaf.s", "leaf.o"):
        (scratch / name).unlink(missing_ok=True)
    fixture_payload, fixture_encoded, scripts = fixture_archive()
    put(receipt, "fixture-scripts.json.gz.b64", fixture_encoded)
    core = prep["build"]["core"]
    storage = {}

    def run_cli(case):
        return run_case(run, case, receipt, manifest, prefix, core, storage)

    rows = [run_cli("baseline-miss"), run_cli("baseline-hit")]
    require(rows[0]["before"] == {"exe": None, "cache": {}, "residue": []}
            and rows[1]["before"] == rows[0]["after"], "baseline publication state chain differs")
    install_persistent(run, prefix)
    try:
        for base in EXACT:
            create_case_fixtures(run, base, scripts)
            try:
                rows.append(run_cli(base))
                rows.append(run_cli(base + "-hit"))
            finally:
                remove_case_fixtures(run, base)
        for case in OVER:
            create_case_fixtures(run, case, scripts)
            try:
                rows.append(run_cli(case))
            finally:
                remove_case_fixtures(run, case)
    finally:
        remove_persistent(run)
    require(all(previous["after"] == after["before"] for previous, after in zip(rows, rows[1:])),
            "the CLI publication state chain differs")
    core_after = common.verify_core_on_disk(run, prep, candidate)
    require(common.materials(manifest) == fixed and common.root_inventory(run) == prep["private_root"]
            and cli_dependencies() == dependencies
            and all(package_tree(run / "cli-source/node_modules" / name) == {
                key: row[key] for key in ("bytes", "files", "sha256")
            } for name, row in dependencies.items())
            and source_file.read_bytes() == source, "fixed materials or source changed during the probe")
    witness_rows = {row["case"]: row["witness"] for row in rows}
    fixture_rows = {row["case"]: row["fixtures_before"] for row in rows}
    identity_records = {}
    for name, (encoded, data) in sorted(storage.items()):
        identity_records[name] = {"bytes": len(data), "sha256": sha(data),
                                  "encoded_gzip_base64_bytes": len(encoded)}
    spec_rows = {}
    for case in CASES:
        spec = case_spec(case)
        spec_rows[case] = {
            "root_script": script_key_for_path(case, f"{run}/{SCRIPT_REL}") if spec["root"] is not None else None,
            "root_bytes": spec["text_bytes"], "root_tokens": spec["script_tokens"],
            "root_references": spec["script_references"], "chain": sorted(spec["chain"], key=lambda item: int(item[1:])),
            "leaf_references": spec["leaf_refs"], "empty_as_needed_groups": spec["groups"],
        }
    script_meta = {}
    for name, data in scripts.items():
        tokens = script_token_count(data.decode())
        script_meta[name] = {"bytes": len(data), "sha256": sha(data), "tokens": len(tokens),
                             "references": len(script_references_of(tokens))}
    return {
        "schema_version": SCHEMA, "batch": BATCH, "complete": True, "head": HEAD, "checkout_head": HEAD,
        "checkout_path": REPO.as_posix(), "branch": prepare.git("branch", "--show-current").decode().strip(),
        "platform": platform.platform(), "platform_family": "wsl-linux-x86_64",
        "kernel": platform.release(), "distribution": platform.freedesktop_os_release().get("PRETTY_NAME"),
        "python": platform.python_version(), "bun_path": prepare.BUN, "bun": smoke["bun"]["stdout"].strip(),
        "run_dir": str(run), "archive": prep["archive"], "cli_archive": cli_archive, "cli_dependencies": dependencies,
        "prepare": prep, "core_after": core_after, "fixed_materials": fixed, "warmup": smoke, "warmup_env": env,
        "leaf_compile": leaf_build | {"stdout": result.stdout.decode(), "stderr": result.stderr.decode(),
                                      "assembly": ASSEMBLY.decode()},
        "fixture_source": {"assembly": ASSEMBLY.decode(), "prefix_bytes": len(prefix),
                           "prefix_sha256": sha(prefix), "compiler": clang},
        "fixture_scripts": script_meta,
        "fixture_scripts_archive": {"bytes": len(fixture_payload), "sha256": sha(fixture_payload)},
        "case_specs": spec_rows,
        "identity_records": identity_records,
        "witness": witness_rows, "fixture_rows": fixture_rows,
        "source_path": prepare.SOURCE, "source_sha256": sha(source),
        "source_blobs": {path: sha(prepare.repo_blob(path)) for path in SOURCE_FILES},
        "limits": common.LIMITS, "budget_policy": common.BUDGET_POLICY, "measurement": common.MEASUREMENT,
        "records": rows, "not_run": NOT_RUN,
    }


def main():
    require(__debug__, "probe requires Python without optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", type=Path, required=True)
    parser.add_argument("--receipt", type=Path, required=True)
    args = parser.parse_args()
    common.capture = collect
    common.run_probe(args.run_dir, args.receipt)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"probe: {error}")
