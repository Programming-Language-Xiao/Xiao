"""Verify raw and published R8 exact-graph CLI receipts offline and live."""

import argparse
import base64
import copy
from collections import Counter
from functools import cache
import gzip
import io
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import zlib

from framework import ASSET, BATCH, HEAD, HERE, PREVIOUS, REPO, checks, prepare
import probe

checks.RECEIPT_PATH = PREVIOUS  # keep the r8-inputs reference measurements at their original path

CAPTURE_SHA256 = "68eac853910e425dca38168d7ed55f065d10894137cf346d8cf6faf8be1504d9"
CAPTURE_CORE = {
    "sha256": "f50f2d1c2a8470e13a2af03469d2bedaa9d4754a0398478092c0e27a135b2f8b",
    "bytes": 97462120,
    "candidate_manifest_sha256": "3165069c2d118a5705576bfcd5cceef4a76834c3527c44d34603dc4c5de2eae6",
}
LEAF_PREFIX = (448, "c949137f988d0f4d0c0711cf284918eca8d081aa55c47d059a7b45f2ba09ebcb")
ELF_SIZES = {
    "107a7ee4f8e10d3d6bfcbde84a77b7e29a8681e1037601a10d7dea0ac32c8e90": (7689176, 2885209),
    "648f175ea3f2d5efd800f87fca9ee0eea223289cbf553a6d4b0198b37289a6db": (8138488, 2889985),
    "630a92ac116ba53206449eae7a46f2cd32837de6c9776b7ed3b298a79ea680a9": (7695576, 2888041),
    "9a0d50d6d68b5c02a0120b772c59ffd2f0a6668be9a805002867ef6e47197bb1": (8138280, 2890213),
}
SUPPORT = set(prepare.CAPTURE_SUPPORT)
PUBLICATION_SUPPORT = {"README.md", "commands.md", "verify.py", "verify-regressions.py"}
PUBLICATION_FIELDS = {"graph_lookups_per_pass", "regression_tests"}
REGRESSION_TESTS = {"windows": 118, "wsl": 124}
GROUPS = ("baseline", "nodes", "depth", "tokens")
GROUP_MISS = {"baseline": "baseline-miss", "nodes": "exact-4096-nodes",
              "depth": "exact-32-depth", "tokens": "exact-16384-tokens"}
GATES = checks.GATES
DOMAIN = probe.common.DOMAIN
require = prepare.require
sha = prepare.sha
parse = prepare.unique_json
canonical = checks.canonical


def same(actual, expected, label):
    checks.same(actual, expected, label)
    if isinstance(actual, (dict, list, tuple, int, float)):
        require(canonical(actual) == canonical(expected), f"{label}: value types differ")


def artifact_names():
    names = {"candidate-linux.json", "cargo.log", "leaf-prefix.o.b64",
             "fixture-scripts.json.gz.b64", "cleanup.json"}
    for group in GROUPS:
        names.update({f"{group}.identity.json.gz.b64", f"{group}.success.json.gz.b64"})
    for case in probe.CASES:
        names.update(f"{case}.{suffix}" for suffix in probe.STREAMS)
    for case in probe.TRACED:
        names.add(f"{case}.trace.gz.b64")
    return names


def capture_digest(summary):
    captured = copy.deepcopy(summary)
    captured["artifacts"].pop("validation.json", None)
    captured["supporting_artifacts"] = {name: captured["supporting_artifacts"][name] for name in SUPPORT}
    for name in PUBLICATION_FIELDS:
        captured.pop(name, None)
    return sha(canonical(captured))


def verify_indexes(files, summary, raw):
    artifacts = artifact_names() | (set() if raw else {"validation.json"})
    support = SUPPORT if raw else SUPPORT | PUBLICATION_SUPPORT
    same(set(summary["artifacts"]), artifacts, "artifact index")
    same(set(summary["supporting_artifacts"]), support, "support index")
    same(set(files), artifacts | support | {"summary.json"}, "receipt file set")
    for name, digest in (summary["artifacts"] | summary["supporting_artifacts"]).items():
        require(checks.digest_hex(digest) and sha(files[name]) == digest, f"{name}: indexed digest differs")
    for name in support:
        require(files[name] == (HERE / name).read_bytes(), f"{name}: differs from trusted checkout")


def verify_checkout(skip_status):
    checkout = prepare.git("rev-parse", "HEAD").decode().strip()
    same(prepare.git("diff", "--name-only", "--no-ext-diff", "--ignore-submodules=none",
                     HEAD, checkout, "--", *prepare.PRODUCTION_INPUTS),
         b"", "checkout HEAD production inputs")
    program, repo = prepare.checkout_git_location()
    location = {"program": program, "repo": repo}
    prepare.git("-c", "core.safecrlf=false", "diff", "--quiet", "--no-ext-diff", checkout, "--",
                *prepare.PRODUCTION_INPUTS, **location)
    original = prepare.repo_blob(prepare.MANIFEST)
    require((REPO / prepare.MANIFEST).read_bytes() in (original, original.replace(b"\n", b"\r\n")),
            "working-tree manifest differs from the pinned blob")
    if skip_status:
        return "not_run"
    lines = prepare.git("--no-optional-locks", "status", "--porcelain=v1", "--untracked-files=normal",
                        "--no-renames", **location).decode().splitlines()
    unexpected = [line for line in lines if line != "?? .codex-tmp/"
                  and line != f"?? {ASSET}/"]
    require(not unexpected, f"unexpected checkout status: {unexpected}")
    return "ok"


@cache
def pinned_sources():
    source = prepare.repo_blob(prepare.SOURCE)
    blobs = {path: prepare.repo_blob(path) for path in probe.SOURCE_FILES}
    backend = prepare.repo_blob("core/rust/crates/xiao-codegen-llvm/src/build.rs")
    return sha(source), {path: sha(raw) for path, raw in blobs.items()}, {
        Path(path).name: raw.decode() for path, raw in blobs.items()
    }, backend.decode(), probe.cli_snapshot(), prepare.repo_blob("bun.lock")


def ordered(text, markers, label):
    offsets = [text.index(marker) for marker in markers]
    require(offsets == sorted(set(offsets)), f"{label}: source order differs")


def verify_sources(summary):
    source_sha, blobs, by_name, backend, cli_archive, lock = pinned_sources()
    same((summary["source_path"], summary["source_sha256"]), (prepare.SOURCE, source_sha), "Xiao source")
    same(summary["source_blobs"], blobs, "product source digests")
    link_text = by_name["link_text.rs"]
    for marker in ("const MAX_DEPTH: usize = 32;", "const MAX_TOKENS: usize = 16_384;",
                   "const MAX_REFERENCES: usize = 4096;",
                   "pub(super) const TEXT_BYTES: usize = 1024 * 1024;"):
        require(marker in link_text, f"link_text limit missing: {marker}")
    bind = link_text.split("pub(super) fn bind_budget(", 1)[1].split("fn visit(", 1)[0]
    ordered(bind, ["budget.node()?", "visit(path, roots"], "script entry node budget")
    visit = link_text.split("fn visit(", 1)[1].split("fn check_explicit_path", 1)[0]
    ordered(visit, ["budget.check()?", "let canonical = std::fs::canonicalize(path)",
                    "let (bytes, sha256) = budget.read(&canonical, tbd_hint)?",
                    "drop(bytes);", "for reference in paths", "budget.node()?",
                    "if depth + 1 >= MAX_DEPTH", 'return Err(failure(3, "link-script-depth"));',
                    'let target = if let Some(name) = reference.strip_prefix("-l")',
                    "references.push(visit(&target, roots, active, depth + 1, budget)?)"],
           "script recursion node/depth budget order")
    refs = link_text.split("fn script_references(", 1)[1].split("#[cfg(test)]", 1)[0]
    ordered(refs, ["if tokens.len() > MAX_TOKENS",
                   'return Err(failure(7, "link-script-token-budget"));',
                   "if paths.len() > MAX_REFERENCES",
                   'return Err(failure(3, "link-script-depth"));',
                   "if paths.len() >= MAX_REFERENCES",
                   'return Err(failure(7, "identity-resource-budget"));',
                   "group(&tokens, &mut at, &mut paths, false, budget)?;"],
            "script token/reference bounds")
    budget = by_name["identity_budget.rs"]
    for marker in ("const MAX_LOOKUPS: usize = 65_536;",
                   "Self::new(deadline, 4096, 512 * 1024 * 1024)",
                   "self.nodes > self.max_nodes", "self.bytes > self.max_bytes",
                   "self.lookups >= MAX_LOOKUPS"):
        require(marker in budget, f"identity budget marker missing: {marker}")
    hash_file = budget.split("fn hash_file(", 1)[1].split("#[cfg(test)]", 1)[0]
    ordered(hash_file, ["let metadata = std::fs::metadata(path)",
                        "if metadata.len() > self.max_bytes - self.bytes",
                        "return Err(failure(7, RESOURCE_STAGE))",
                        "let mut file = File::open(path)",
                        "if opened.len() > self.max_bytes - self.bytes",
                        "let mut hash = Sha256::new()",
                        "let remaining = (self.max_bytes - self.bytes).min(BLOCK_BYTES as u64)",
                        "if remaining == 0", "let mut probe = [0u8; 1]",
                        ".read(&mut probe)", "if read == 0",
                        ".read(&mut block[..remaining])", "self.bytes += n as u64",
                        "hash.update(&block[..n])"], "streaming hash")
    ordered(by_name["tools.rs"], ("super::inputs::directory_identity(directories, deadline)?",
                   "let mut script_budget = Budget::link_inputs(deadline);", "if module.uses_runtime",
                   "for arg in &request.toolchain.native_static_libraries",
                   "for path in &tools.link_inputs", "let before_identity", "let after_identity"),
            "shared identity budget order")
    ordered(by_name["obfuscation.rs"], ("let (link_identity, resolved_link_args) = tools::link_identity",
                   "if cache.exists()", "let mut artifact = builder.link_module",
                   "if tools::link_identity(request, &artifact.module, &tools)?",
                   "let published_bytes = publish"), "link and publication order")
    require(".map(runtime_fingerprint)" in by_name["toolchain.rs"]
            and re.search(r"fn runtime_fingerprint\([^)]*\) -> String \{\s*match fs::read\(path\)",
                          by_name["toolchain.rs"])
            and "let fingerprint = request.toolchain.fingerprint_with_components(" in backend,
            "unbudgeted backend Runtime fingerprint source differs")
    same(summary["cli_archive"], cli_archive, "canonical CLI snapshot")
    deps = summary["cli_dependencies"]
    same(set(deps), set(probe.CLI_PACKAGES), "CLI dependency set")
    for name, version in probe.CLI_PACKAGES.items():
        row = deps[name]
        require(f'"{name}@{version}"'.encode() in lock, "Bun lock dependency differs")
        same(row, {"origin": f"node_modules/.bun/{name}@{version}/node_modules/{name}", "version": version,
                   "bytes": row["bytes"], "files": row["files"], "sha256": row["sha256"]}, "CLI dependency record")
        require(checks.positive(row["bytes"]) and checks.positive(row["files"]) and checks.digest_hex(row["sha256"]),
                "CLI dependency tree digest or count differs")


def decode_gz_b64(data, name):
    require(data.endswith(b"\n") and data.count(b"\n") == 1, f"{name}: expected one encoded line")
    compressed = base64.b64decode(data.strip(), validate=True)
    require(base64.b64encode(compressed) + b"\n" == data, f"{name}: noncanonical base64")
    with gzip.GzipFile(fileobj=io.BytesIO(compressed)) as stream:
        raw = stream.read(prepare.MAX_EVIDENCE + 1)
    require(len(raw) < prepare.MAX_EVIDENCE, f"{name}: decoded payload exceeds 1 MiB")
    canonical_gz = gzip.compress(raw, compresslevel=9, mtime=0)
    require(compressed[:9] == canonical_gz[:9] and compressed[10:] == canonical_gz[10:]
            and compressed[9] in (canonical_gz[9], 0xFF, 0x03),
            f"{name}: noncanonical gzip encoding")
    return raw


def tokenize_script(text):
    tokens, rest = [], text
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


def parse_script(text):
    tokens = tokenize_script(text)
    require(tokens, "empty fixture script")
    at = 0
    if tokens[0] == "OUTPUT_FORMAT":
        require(tokens[1:4] == ["(", "elf64-x86-64", ")"], "fixture output format differs")
        at = 4
    paths, groups = [], 0

    def group(nested):
        nonlocal at, groups
        require(at < len(tokens), "fixture script grammar ended early")
        keyword = tokens[at]
        if not nested:
            require(keyword in ("GROUP", "INPUT"), "fixture top-level directive differs")
        else:
            require(keyword == "AS_NEEDED", "fixture nested directive differs")
            groups += 1
        at += 1
        require(tokens[at] == "(", "fixture opening parenthesis missing")
        at += 1
        while tokens[at] != ")":
            token = tokens[at]
            if token == "AS_NEEDED":
                require(not nested, "fixture nested AS_NEEDED")
                group(True)
            else:
                valid = (token.startswith("-l") and len(token) > 2
                         and all(c.isalnum() or c in "_+.-" for c in token[2:])) or (
                    token.startswith("/") and all(c.isalnum() or c in "/_+.-" for c in token)) or (
                    not token.startswith("-") and token not in (".", "..")
                    and all(c.isalnum() or c in "_+.-" for c in token))
                require(valid, f"fixture script invalid token: {token!r}")
                paths.append(token)
                at += 1
        at += 1

    group(False)
    require(at == len(tokens) and paths, "fixture script trailing tokens or empty")
    return {"tokens": len(tokens), "references": paths, "groups": groups}


def verify_fixtures(files, summary, manifest):
    run = summary["run_dir"]
    payload = decode_gz_b64(files["fixture-scripts.json.gz.b64"], "fixture-scripts")
    require(summary["fixture_scripts_archive"] == {"bytes": len(payload), "sha256": sha(payload)},
            "fixture script archive metadata differs")
    scripts_json = parse(payload)
    require(payload == probe.common.rust_json(scripts_json) + b"\n", "fixture script archive is not canonical")
    trusted = {name: value.decode() for name, value in probe.fixture_scripts().items()}
    same(scripts_json, trusted, "fixture script archive contents")
    scripts = {name: value.encode() for name, value in scripts_json.items()}
    expected_meta = {}
    parsed = {}
    for name, data in scripts.items():
        require(b"\r" not in data and data.endswith(b"\n") and len(data) < prepare.MAX_EVIDENCE,
                f"{name}: fixture script is not bounded LF text")
        parsed[name] = parse_script(data.decode())
        expected_meta[name] = {"bytes": len(data), "sha256": sha(data), "tokens": parsed[name]["tokens"],
                               "references": len(parsed[name]["references"])}
    same(summary["fixture_scripts"], expected_meta, "fixture script metadata")
    prefix_encoded = files["leaf-prefix.o.b64"]
    require(prefix_encoded.endswith(b"\n") and prefix_encoded.count(b"\n") == 1, "leaf prefix line differs")
    prefix = base64.b64decode(prefix_encoded.strip(), validate=True)
    require(base64.b64encode(prefix) + b"\n" == prefix_encoded and prepare.elf_x64(prefix)
            and int.from_bytes(prefix[16:18], "little") == 1 and len(prefix) < 4096,
            "leaf prefix is not a canonical relocatable ELF encoding")
    same((len(prefix), sha(prefix)), LEAF_PREFIX, "fixed clang leaf prefix")
    require(b".note.GNU-stack\0" in prefix and b"_start\0" not in prefix,
            "leaf object section or symbols differ")
    clang = next(row["path"] for row in manifest["files"] if row["role"] == "clang")
    compile_row = summary["leaf_compile"]
    same(compile_row, {"argv": [clang, "-target", prepare.RUST_TARGET, "-c", "-x", "assembler",
                                "leaf.s", "-o", "leaf.o"], "cwd": f"{run}/scratch", "exit": 0,
                       "elapsed_ns": compile_row["elapsed_ns"], "stdout": "", "stderr": "",
                       "assembly": probe.ASSEMBLY.decode()}, "leaf compiler invocation")
    require(checks.positive(compile_row["elapsed_ns"])
            and compile_row["elapsed_ns"] <= probe.common.WARMUP_TIMEOUT * 10**9,
            "leaf compile elapsed time differs")
    same(summary["fixture_source"], {"assembly": probe.ASSEMBLY.decode(), "prefix_bytes": len(prefix),
                                     "prefix_sha256": sha(prefix), "compiler": clang}, "fixture source")
    require(parsed["nodes"]["tokens"] == 4086 and len(parsed["nodes"]["references"]) == 4083
            and parsed["nodes"]["references"].count(probe.LEAF_NAME) == 4082
            and parsed["nodes"]["references"][0] == probe.RUNTIME_NAME, "nodes script counts differ")
    require(parsed["tokens"]["tokens"] == 16384 and len(parsed["tokens"]["references"]) == 4081
            and parsed["tokens"]["references"].count(probe.LEAF_NAME) == 4080
            and parsed["tokens"]["groups"] == 4100, "tokens script counts differ")
    require(parsed["nodes-over"]["tokens"] == 4087 and len(parsed["nodes-over"]["references"]) == 4084
            and 13 + 4084 == 4097, "nodes-over script counts differ")
    require(parsed["tokens-over"]["tokens"] == 16385 and len(parsed["tokens-over"]["references"]) == 4082
            and parsed["tokens-over"]["groups"] == 4100 and 16385 > 16384, "tokens-over counts differ")
    require(parsed["depth-root"]["tokens"] == 5
            and parsed["depth-root"]["references"] == [probe.RUNTIME_NAME, "d1"], "depth root script differs")
    for index in range(1, 31):
        key = f"depth-d{index}"
        target = f"d{index + 1}" if index < 30 else probe.LEAF_NAME
        require(parsed[key]["tokens"] == 4 and parsed[key]["references"] == [target], key)
    for index in range(1, 32):
        key = f"depth-over-d{index}"
        target = f"d{index + 1}" if index < 31 else probe.LEAF_NAME
        require(parsed[key]["tokens"] == 4 and parsed[key]["references"] == [target], key)
    require(scripts["depth-over-root"] == scripts["depth-root"], "depth-over root differs")
    require(all(len(item) < 1024 * 1024 for item in scripts.values()), "fixture script text cap differs")
    # Fixture state per row.
    runtime_material = next(item for item in summary["fixed_materials"] if item["path"] == prepare.RUNTIME)
    for case in probe.CASES:
        spec = probe.case_spec(case)
        same(summary["case_specs"][case], {
            "root_script": probe.script_key_for_path(case, f"{run}/{probe.SCRIPT_REL}") if spec["root"] is not None else None,
            "root_bytes": spec["text_bytes"], "root_tokens": spec["script_tokens"],
            "root_references": spec["script_references"],
            "chain": sorted(spec["chain"], key=lambda item: int(item[1:])),
            "leaf_references": spec["leaf_refs"], "empty_as_needed_groups": spec["groups"],
        }, f"{case} case specification")
        row = next(item for item in summary["records"] if item["case"] == case)
        expected = []
        for path in probe.fixture_paths(run, case):
            name = Path(path).name
            if name == probe.LEAF_NAME:
                bytes_, digest = len(prefix), sha(prefix)
            elif name == probe.RUNTIME_NAME:
                bytes_, digest = runtime_material["bytes"], runtime_material["sha256"]
            else:
                data = scripts[probe.script_key_for_path(case, path)]
                bytes_, digest = len(data), sha(data)
            expected.append({"path": path, "bytes": bytes_, "sha256": digest, "mode": 0o444,
                             "allocated_bytes": bytes_ + (-bytes_ % 4096)})
        actual = row["fixtures_before"]
        same(actual, row["fixtures_after"], f"{case} fixture stability")
        same(summary["fixture_rows"][case], actual, f"{case} fixture archive row")
        same(len(actual), len(expected), f"{case} fixture count")
        for record, want in zip(actual, expected):
            require(checks.positive(record["mtime_ns"])
                    and checks.source_epoch_ns() <= record["mtime_ns"] <= row["epoch_start_ns"],
                    f"{case} fixture mtime differs")
            same({key: value for key, value in record.items() if key != "mtime_ns"},
                 want, f"{case} fixture metadata")
    same(set(summary["fixture_rows"]), set(probe.CASES), "fixture row set")
    same(set(summary["case_specs"]), set(probe.CASES), "case specification set")
    return scripts, parsed, prefix


def expected_identities(base, scripts, prefix):
    identities = {"baseline": copy.deepcopy(base)}
    runtime_sha = base["runtime_link_inputs"]["archives"][0]["sha256"]
    leaf_sha = sha(prefix)
    base_entries = base["runtime_link_inputs"]["sdk_crt_search_inputs"][0]["files"]

    def tree(sha_value, refs=()):
        return {"references": list(refs), "residual": None, "sha256": sha_value}

    def inventory(extra):
        entries = [dict(row) for row in base_entries] + [dict(row) for row in extra]
        return [{"files": sorted(entries, key=lambda row: row["name"])}]

    for group, key, leaf_count in (("nodes", "nodes", 4082), ("tokens", "tokens", 4080)):
        identity = copy.deepcopy(base)
        links = identity["runtime_link_inputs"]
        refs = [tree(runtime_sha), *[tree(leaf_sha) for _ in range(leaf_count)]]
        links["archives"] = [tree(sha(scripts[key]), refs)]
        links["sdk_crt_search_inputs"] = inventory([
            {"name": probe.LEAF_NAME, "sha256": leaf_sha},
            {"name": probe.RUNTIME_NAME, "sha256": runtime_sha}])
        identities[group] = identity
    identity = copy.deepcopy(base)
    links = identity["runtime_link_inputs"]
    node = tree(leaf_sha)
    for index in range(30, 0, -1):
        node = tree(sha(scripts[f"depth-d{index}"]), [node])
    links["archives"] = [tree(sha(scripts["depth-root"]), [tree(runtime_sha), node])]
    extra = [{"name": probe.LEAF_NAME, "sha256": leaf_sha},
             {"name": probe.RUNTIME_NAME, "sha256": runtime_sha}]
    extra.extend({"name": f"d{index}", "sha256": sha(scripts[f"depth-d{index}"])} for index in range(1, 31))
    links["sdk_crt_search_inputs"] = inventory(extra)
    identities["depth"] = identity
    return identities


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
    return {"archive_documents": docs, "archive_edges": edges,
            "graph_nodes": docs + len(links["native"]) + len(links["before"]) + len(links["after"]),
            "graph_depth": deepest, "native_inputs": len(links["native"]),
            "before_inputs": len(links["before"]), "after_inputs": len(links["after"])}


def expected_witness(case, identity, spec, parsed):
    base = case[:-4] if case.endswith("-hit") else case
    root_key = probe.script_key_for_path(case, f"{probe.SCRIPT_REL}") if spec["root"] is not None else None
    tokens = parsed[root_key] if root_key else None
    text_refs = len(tokens["references"]) if tokens else 0
    chain_names = sorted(spec["chain"], key=lambda item: int(item[1:]))
    if base == "over-depth-33":
        chain_keys = [f"depth-over-{name}" for name in chain_names]
    elif base == "exact-32-depth":
        chain_keys = [f"depth-{name}" for name in chain_names]
    else:
        chain_keys = []
    chain_refs = sum(len(parsed[key]["references"]) for key in chain_keys)
    chain_tokens = sum(parsed[key]["tokens"] for key in chain_keys)
    chain_bytes = sum(len(probe.script_for_case(case)[1][name]) for name in chain_names)
    leaf_refs = tokens["references"].count(probe.LEAF_NAME) if tokens else 0
    leaf_refs += sum(parsed[key]["references"].count(probe.LEAF_NAME) for key in chain_keys)
    witness = {
        "script_tokens": tokens["tokens"] if tokens else 0,
        "script_text_bytes": len(probe.script_for_case(case)[0]) if spec["root"] is not None else 0,
        "script_references": text_refs,
        "empty_as_needed_groups": tokens["groups"] if tokens else 0,
        "chain_scripts": len(chain_names), "chain_tokens": chain_tokens,
        "chain_text_bytes": chain_bytes,
        "total_script_tokens": (tokens["tokens"] if tokens else 0) + chain_tokens,
        "total_script_text_bytes": (len(probe.script_for_case(case)[0]) if spec["root"] is not None else 0) + chain_bytes,
        "total_script_references": text_refs + chain_refs, "leaf_references": leaf_refs,
        "allowed_nodes": 4096, "allowed_depth_layers": 32, "allowed_tokens": 16384,
        "allowed_references": 4096, "allowed_text_bytes": 1024 * 1024,
    }
    if identity is not None:
        stats = identity_stats(identity)
        require(stats["archive_edges"] == witness["total_script_references"],
                f"{case}: identity edges differ from script references")
        witness.update(stats | {"measured_from": "published_identity"})
    else:
        witness["measured_from"] = "fixture_script_and_rejection"
    if base == "exact-32-depth":
        witness.update({"script_layers": 31, "leaf_layer": 32})
    if base == "over-nodes-4097":
        witness["attempted_nodes"] = 13 + text_refs
    if base == "over-depth-33":
        witness.update({"script_layers": 32, "attempted_depth_layer": 33})
    return witness


def verify_measurement(row, traced, run):
    elapsed, start, end, rss = (row[key] for key in ("elapsed_ns", "epoch_start_ns", "epoch_end_ns", "rss"))
    sleep = probe.common.POLL_NS
    require(checks.positive(elapsed) and elapsed <= probe.common.CLI_TIMEOUT * 10**9
            and checks.positive(start) and checks.positive(end)
            and checks.source_epoch_ns() <= start <= end
            and abs(end - start - elapsed) <= sleep, "CLI elapsed time or epoch window differs")
    same(set(rss), {"core_peak_kib", "core_pid", "core_tids", "first_sample_ns", "last_sample_ns",
                    "processes", "samples", "sleep_ns", "traced", "tree_peak_kib"}, "RSS fields")
    first, last, samples = (rss[key] for key in ("first_sample_ns", "last_sample_ns", "samples"))
    require(rss["traced"] is traced and rss["sleep_ns"] == sleep and checks.positive(samples)
            and type(first) is type(last) is int and 0 <= first <= last <= elapsed
            and samples <= elapsed // sleep + 2 and last - first >= (samples - 1) * sleep,
            "RSS sampling window differs")
    processes = rss["processes"]
    pid_samples, pid_peaks, process_keys = Counter(), {}, set()
    for process in processes:
        same(set(process), {"pid", "image", "samples", "peak_kib"}, "RSS process fields")
        pid, image, polls, peak = (process[key] for key in ("pid", "image", "samples", "peak_kib"))
        require(checks.positive(pid) and checks.positive(polls) and checks.positive(peak)
                and image.startswith("/") and (pid, image) not in process_keys, "RSS process record differs")
        process_keys.add((pid, image))
        pid_samples[pid] += polls
        pid_peaks[pid] = max(peak, pid_peaks.get(pid, 0))
    require(processes and max(pid_samples.values()) <= samples, "RSS process samples exceed polls")
    core = [process for process in processes if process["image"] == probe.common.core_path(run)]
    require(len(core) == 1 and type(rss["core_pid"]) is int
            and (core[0]["pid"], core[0]["peak_kib"]) == (rss["core_pid"], rss["core_peak_kib"]),
            "one sampled candidate core is required")
    tids = rss["core_tids"]
    require(all(checks.positive(tid) for tid in tids) and tids == sorted(set(tids))
            and rss["core_pid"] in tids
            and not (set(tids) - {rss["core_pid"]}).intersection(pid_samples),
            "sampled core thread set differs")
    require(checks.positive(rss["tree_peak_kib"]) and checks.positive(rss["core_peak_kib"])
            and max(pid_peaks.values()) <= rss["tree_peak_kib"] <= sum(pid_peaks.values())
            and any(process["image"] == prepare.BUN for process in processes),
            "sampled tree RSS or Bun process differs")


def verify_snapshot(state, present, active, identities, creation_windows, exe_by_group,
                    exe_bytes_by_group, success_payloads, latest_group):
    same(sorted(state), ["cache", "exe", "residue"], "snapshot fields")
    same(state["residue"], [], "snapshot residue")
    exe = state["exe"]
    if active is None:
        require(exe is None and not present, "initial snapshot unexpectedly published")
        same(state["cache"], {}, "cache without a published ELF")
        return
    same(sorted(exe), ["bytes", "identity_sha256", "mode", "mtime_ns", "sha256"], "snapshot EXE fields")
    key = sha(canonical(identities[active]))
    require(exe["sha256"] == exe_by_group[active] and exe["identity_sha256"] == key
            and exe["bytes"] == exe_bytes_by_group[active] and exe["mode"] == 0o755
            and checks.positive(exe["mtime_ns"]), "snapshot EXE binding differs")
    if exe["sha256"] in ELF_SIZES:
        same(exe["bytes"], ELF_SIZES[exe["sha256"]][0], "known published ELF size")
    cache = state["cache"]
    entries = {f"{DOMAIN}/{sha(canonical(identities[group]))}": group for group in present}
    directories = {DOMAIN, *entries}
    leaves = ("artifact", "success.json")
    same(set(cache), directories | {f"{entry}/{leaf}" for entry in entries for leaf in leaves},
         "cache path set")
    for directory in sorted(directories):
        same(set(cache[directory]), {"mode", "mtime_ns"}, f"cache directory fields: {directory}")
        require(cache[directory]["mode"] == 0o755 and checks.positive(cache[directory]["mtime_ns"]),
                f"cache directory metadata differs: {directory}")
    namespace_start, namespace_end = creation_windows[latest_group]
    require(namespace_start <= cache[DOMAIN]["mtime_ns"] <= namespace_end,
            "cache namespace mtime outside creating miss window")
    for entry, group in entries.items():
        created, completed = creation_windows[group]
        require(created <= cache[entry]["mtime_ns"] <= completed,
                f"cache entry directory mtime outside creating miss window: {group}")
        for leaf in leaves:
            name = f"{entry}/{leaf}"
            same(set(cache[name]), {"mode", "mtime_ns", "bytes", "sha256"}, f"cache {leaf} regular-file fields")
            require(created <= cache[name]["mtime_ns"] <= completed,
                    f"cache mtime outside case window: {name}")
        artifact = cache[f"{entry}/artifact"]
        success = cache[f"{entry}/success.json"]
        same((artifact["bytes"], artifact["sha256"], artifact["mode"]),
             (exe_bytes_by_group[group], exe_by_group[group], 0o755),
             f"cached artifact metadata: {group}")
        same((success["bytes"], success["sha256"], success["mode"]),
             (len(success_payloads[group]), sha(success_payloads[group]), 0o644),
             f"cached success metadata: {group}")


READ_EVENT = re.compile(r'^(?P<fd>\d+)<(?P<path>/[^>]+)>, ""(?P<more>\.\.\.)?, (?P<request>\d+)$')


def trace_plan(case, manifest, run, summary, prefix, scripts, parsed):
    base = case[:-4] if case.endswith("-hit") else case
    spec = probe.case_spec(case)
    runtime_size = next(row["bytes"] for row in summary["fixed_materials"]
                        if row["path"] == prepare.RUNTIME)
    leaf_size = len(prefix)
    private = summary["prepare"]["private_root"]
    material_size = {row["path"]: row["bytes"] for row in summary["fixed_materials"]}
    script_path = f"{run}/{probe.SCRIPT_REL}"
    runtime_path = f"{run}/{probe.RUNTIME_REL}"
    leaf_path = f"{run}/{probe.LEAF_REL}"
    chain_names = sorted(spec["chain"], key=lambda item: int(item[1:]))
    chain_prefix = "depth-over-" if base == "over-depth-33" else "depth-"
    root_key = probe.script_key_for_path(case, script_path)

    inventory = []
    names = sorted([*private, probe.LEAF_NAME, probe.RUNTIME_NAME, *chain_names])
    for name in names:
        if name == probe.LEAF_NAME:
            inventory.append((f"{run}/link-root/{name}", leaf_size, "budget"))
        elif name == probe.RUNTIME_NAME:
            inventory.append((f"{run}/link-root/{name}", runtime_size, "budget"))
        elif name in private:
            inventory.append((f"{run}/link-root/{name}", private[name]["bytes"], "budget"))
        else:
            inventory.append((f"{run}/link-root/{name}", len(scripts[f"{chain_prefix}{name}"]), "budget"))

    def expand_script(key, path, depth):
        rows = [(path, len(scripts[key]), "budget")]
        for token in parsed[key]["references"]:
            if depth + 1 >= 32:
                continue
            if token == probe.RUNTIME_NAME:
                rows.append((runtime_path, runtime_size, "budget"))
            elif token == probe.LEAF_NAME:
                rows.append((leaf_path, leaf_size, "budget"))
            else:
                rows.extend(expand_script(f"{chain_prefix}{token}", f"{run}/link-root/{token}", depth + 1))
        return rows

    graph = expand_script(root_key, script_path, 0)
    if base == "over-tokens-16385":
        graph = [(script_path, len(scripts[root_key]), "budget")]
    elif base == "over-depth-33":
        pass
    else:
        for name in ("libgcc_s.so", "libutil.a", "librt.a", "libpthread.a", "libm.so",
                     "libdl.a", "libc.so"):
            graph.append((f"{run}/link-root/{name}", private[name]["bytes"], "budget"))
        startup = list(manifest["link_inputs_before"])
        if base == "over-nodes-4097":
            startup = startup + list(manifest["link_inputs_after"][:1])
        else:
            startup = startup + list(manifest["link_inputs_after"])
        graph.extend((path, material_size[path], "budget") for path in startup)

    pass_reads = inventory + graph
    if base in probe.OVER:
        return {"expected": pass_reads, "inventory": inventory, "graph": graph, "passes": 1,
                "pass_read_count": len(expand_read_expectations(pass_reads)),
                "middle_read_count": 0, "pass1_offset": 0, "pass2_offset": 0}
    core = summary["prepare"]["build"]["core"]
    middle = [(core["path"], core["bytes"], "fsread"),
              (script_path, len(scripts[root_key]), "fsread")]
    linker_path = next(item["path"] for item in manifest["files"] if item["role"] == "linker")
    linker_alias = linker_path.rsplit("/", 1)[0] + "/lld"
    digest = (linker_alias, material_size[linker_path], "fsread")
    digest_middle = 2 if case.endswith("-hit") else 4
    expected = ([digest] * 9 + pass_reads + [middle[0]] + [digest] * digest_middle
                + [middle[1]] + [digest] + pass_reads)
    expanded = expand_read_expectations(expected)
    pass_count = len(expand_read_expectations(pass_reads))
    return {"expected": expected, "inventory": inventory,
            "graph": graph, "passes": 2, "middle": middle,
            "pass_read_count": pass_count,
            "middle_read_count": len(expand_read_expectations(middle)),
            "pass1_offset": len(expand_read_expectations([digest] * 9)),
            "pass2_offset": len(expanded) - pass_count,
            "pass_bytes": sum(item[1] for item in pass_reads)}


def expand_read_expectations(rows):
    out = []
    for path, size, kind in rows:
        if kind == "budget":
            full, rem = divmod(size, 65536)
            out.extend((path, 65536, 65536) for _ in range(full))
            if rem:
                out.append((path, 65536, rem))
            out.append((path, 65536, 0))
        else:
            out.append((path, size, size))
            out.append((path, 32, 0))
    return out


def parse_read_event(event):
    match = READ_EVENT.fullmatch(event["args"])
    require(match is not None, f"unparsed read arguments: {event['args']}")
    fd, path, more, request = match.group("fd"), match.group("path"), match.group("more"), int(match.group("request"))
    require(re.fullmatch(r"\d+", event["result"]) is not None, "read result is not numeric")
    result = int(event["result"])
    require((result > 0) == (more == "..."), "read buffer annotation disagrees with result")
    return fd, path, request, result


def fixed_linker_paths(manifest):
    linker = next(item["path"] for item in manifest["files"] if item["role"] == "linker")
    return linker, linker.rsplit("/", 1)[0] + "/lld"


def verify_trace(files, row, manifest, run, summary, prefix, scripts, parsed, linker_pids):
    case = row["case"]
    base = case[:-4] if case.endswith("-hit") else case
    _, _, _, filters = probe.case_command(run, case, manifest)
    require(bool(filters), f"{case}: trace filters missing")
    linker, linker_alias = fixed_linker_paths(manifest)
    filter_set = set(filters)
    if base not in probe.OVER:
        filter_set |= {linker, linker_alias}
    events = checks.read_trace_events(files, row, filter_set)
    executions = [event for event in events if event["syscall"] in ("execve", "execveat")]
    reads = [event for event in events if event["syscall"] == "read"]
    require(len(executions) + len(reads) == len(events), f"{case}: unexpected traced syscall")
    core = probe.common.core_path(run)
    core_execs = [event for event in executions if core in event["paths"]]
    require(len(core_execs) == 1 and core_execs[0]["syscall"] == "execve"
            and core_execs[0]["result"] == "0"
            and re.fullmatch(rf'"{re.escape(core)}", \[\.\.\.\], 0x[0-9a-f]+ /\* [0-9]+ vars? \*/',
                             core_execs[0]["args"]),
            f"{case}: candidate core execve differs")
    core_exec = core_execs[0]
    rss = row["rss"]
    require(core_exec["tid"] == rss["core_pid"]
            and core_exec["end"] <= row["epoch_start_ns"] + rss["last_sample_ns"],
            f"{case}: core execve differs from sampled core")
    plan = trace_plan(case, manifest, run, summary, prefix, scripts, parsed)
    expected_reads = expand_read_expectations(plan["expected"])
    core_tids = set(rss["core_tids"])
    core_reads = sorted([event for event in reads if event["tid"] in core_tids], key=lambda event: event["start"])
    noncore_reads = sorted([event for event in reads if event["tid"] not in core_tids],
                           key=lambda event: event["start"])
    require(len(core_reads) == len(expected_reads),
            f"{case}: core read count differs: {len(core_reads)} != {len(expected_reads)}")
    require(core_reads and len({event["tid"] for event in core_reads}) == 1,
            f"{case}: core reads must come from one build thread")
    read_tid = core_reads[0]["tid"]
    require(read_tid in core_tids, f"{case}: build reader is not a sampled core thread")
    floor = max(core_exec["end"], row["epoch_start_ns"] + rss["first_sample_ns"])
    for event, (path, request, result) in zip(core_reads, expected_reads):
        require(event["start"] >= floor, f"{case}: core read precedes execution or sampling")
        fd, actual_path, actual_request, actual_result = parse_read_event(event)
        require((actual_path, actual_request, actual_result) == (path, request, result),
                f"{case}: core read differs at {path}")
        require(int(fd) > 0, f"{case}: invalid read descriptor")
    # Non-core reads are the CLI preflight reading the fixed startup objects before core starts.
    startup_sizes = {path: next(item["bytes"] for item in summary["fixed_materials"]
                                if item["path"] == path)
                     for path in manifest["link_inputs_before"] + manifest["link_inputs_after"]}
    for event in noncore_reads:
        fd, path, request, result = parse_read_event(event)
        require(event["end"] <= core_exec["start"] and path in startup_sizes
                and request == 4096 and result == startup_sizes[path] and int(fd) > 0,
                f"{case}: unexpected non-core read event")
    linker_execs = [event for event in executions if event["paths"] & {linker, linker_alias}]
    if base in probe.OVER:
        require(not linker_execs, f"{case}: rejected build executed the linker")
    elif case.endswith("-hit"):
        require(not linker_execs, f"{case}: cache hit invoked the linker")
    else:
        require(len(linker_execs) == 1 and linker_execs[0]["syscall"] == "execve"
                and linker_execs[0]["result"] == "0"
                and re.fullmatch(rf'"(?:{re.escape(linker)}|{re.escape(linker_alias)})", '
                                 r'\[\.\.\.\], 0x[0-9a-f]+ /\* [0-9]+ vars? \*/',
                                 linker_execs[0]["args"]),
                f"{case}: fixed linker execve differs")
        same(linker_pids, {linker_execs[0]["tid"]}, f"{case}: sampled linker PIDs")
        pass_count = plan["pass_read_count"]
        pass1_end = core_reads[plan["pass1_offset"] + pass_count - 1]["end"]
        pass2_start = core_reads[plan["pass2_offset"]]["start"]
        require(pass1_end <= linker_execs[0]["start"] < pass2_start,
                f"{case}: linker does not run between identity passes")
    return {"events": len(events), "reads": len(reads), "expected_reads": len(expected_reads),
            "inventory_inputs": len(plan["inventory"]), "graph_inputs": len(plan["graph"]),
            "passes": plan["passes"], "linker": bool(linker_execs)}


def verify_case(files, row, manifest, run, identities, creation_windows, exe_by_group,
                exe_bytes_by_group, success_payloads, parsed, scripts, summary, prefix):
    case, start, end = (row[key] for key in ("case", "epoch_start_ns", "epoch_end_ns"))
    same(set(row), {"case", "argv", "launched_argv", "cwd", "env", "request_id", "exit", "code", "stage",
                    "cache_hit", "traced", "trace", "stdout", "stderr", "elapsed_ns", "epoch_start_ns",
                    "epoch_end_ns", "rss", "before", "after", "fixtures_before", "fixtures_after",
                    "publication", "witness", "run"}, f"{case} fields")
    work = f"{run}/cli"
    argv, launched, env, paths = probe.case_command(run, case, manifest)
    same((row["argv"], row["launched_argv"], row["env"], row["cwd"]), (argv, launched, env, work), f"{case} launch")
    traced = bool(paths)
    require(row["traced"] is traced and (row["trace"] is not None) is traced, f"{case} trace flag differs")
    verify_measurement(row, traced, run)
    linker, alias = fixed_linker_paths(manifest)
    linker_pids = {process["pid"] for process in row["rss"]["processes"] if process["image"] in (linker, alias)}
    if case in GROUP_MISS.values():
        require(len(linker_pids) <= 1 and linker_pids.isdisjoint(row["rss"]["core_tids"]),
                f"{case}: unexpected fixed linker RSS samples")
    else:
        require(not linker_pids, f"{case}: unexpected fixed linker RSS samples")
    stdout, stderr = (files[f"{case}.{suffix}"] for suffix in probe.STREAMS[:2])
    base_name = case[:-4] if case.endswith("-hit") else case
    stderr_expected = ""
    if traced and base_name not in probe.OVER:
        stderr_expected = (f'{run}/scratch/strace/usr/bin/strace: Requested path "{linker}" '
                           f'resolved into "{alias}"\n')
    require(row["stdout"] == stdout.decode() and row["stderr"] == stderr.decode()
            and stderr.decode() == stderr_expected
            and stdout.count(b"\n") == 1 and stdout.endswith(b"\n"),
            f"{case} CLI streams differ")
    req = probe.common.request_id(run, case)
    same(row["request_id"], req, f"{case} request ID")
    want_run = {"argv": [f"{work}/sub-iterator"], "cwd": work, "exit": 0,
                "elapsed_ns": row["run"]["elapsed_ns"], "stdout_hex": "310a", "stderr_hex": ""}
    same(row["run"], want_run, f"{case} ELF run")
    require(checks.positive(row["run"]["elapsed_ns"]) and row["run"]["elapsed_ns"] <= 15 * 10**9
            and files[f"{case}.run.stdout.log"] == b"1\n" and files[f"{case}.run.stderr.log"] == b"",
            f"{case} ELF runtime output differs")
    base_name = case[:-4] if case.endswith("-hit") else case
    group = probe.case_group(case)
    response = parse(stdout)
    if row["exit"] == 0:
        require(base_name not in probe.OVER and type(row["exit"]) is int
                and row["code"] is row["stage"] is None
                and row["cache_hit"] is case.endswith("-hit"), f"{case} success status differs")
        key = sha(canonical(identities[group]))
        identity = identities[group]
        publication = {"cache_hit": row["cache_hit"], "domain": DOMAIN, "identity_sha256": key,
                       "parameters_version": 1, "passes": ["sub"],
                       "pipeline": identity["pipeline"], "published": True}
        same(response, {"type": "result", "request_id": req, "exit_code": 0, "exit_name": "success",
                        "operation": "build", "diagnostics": [], "report": None, "events": [],
                        "metrics": None, "value": {"kind": "obfuscation",
                                                  "value": canonical(publication).decode()},
                        "artifact": None}, f"{case} publish JSON")
        observed = row["publication"]
        require(observed["sha256"] == exe_by_group[group]
                and observed["identity_sha256"] == key
                and observed["bytes"] == exe_bytes_by_group[group]
                and checks.positive(observed["gzip_base64_bytes"])
                and prepare.MAX_EVIDENCE < observed["gzip_base64_bytes"] <= 2 * observed["bytes"],
                f"{case}: publication token differs")
        require(start <= row["after"]["exe"]["mtime_ns"] <= end, f"{case}: published EXE mtime outside window")
        if case.endswith("-hit"):
            same(row["after"]["cache"], row["before"]["cache"], f"{case} immutable hit cache")
            same({key: value for key, value in row["after"]["exe"].items() if key != "mtime_ns"},
                 {key: value for key, value in row["before"]["exe"].items() if key != "mtime_ns"},
                 f"{case} republished ELF")
            require(row["after"]["exe"]["mtime_ns"] > row["before"]["exe"]["mtime_ns"],
                    f"{case} did not republish the ELF")
        else:
            missing = [key for key in row["after"]["cache"] if key.startswith(f"{DOMAIN}/{sha(canonical(identity))}")
                       and key not in row["before"]["cache"]]
            require(len(missing) == 3, f"{case}: new cache entry missing")
            for name, meta in row["before"]["cache"].items():
                if name != DOMAIN:
                    same(row["after"]["cache"][name], meta, f"{case} preexisting cache entry")
            if row["before"]["cache"]:
                require(row["after"]["cache"][DOMAIN]["mtime_ns"] > row["before"]["cache"][DOMAIN]["mtime_ns"],
                        f"{case}: cache namespace directory mtime did not advance")
    else:
        require(base_name in probe.OVER and row["exit"] == 2 and row["cache_hit"] is None
                and row["publication"] is None, f"{case} rejection fields differ")
        code, phase = probe.EXPECTED_ERRORS[base_name]
        msg = "混淆构建失败；本次未报告发布成功"
        same(response, {"type": "error", "request_id": req, "exit_code": 2, "report": None,
                        "error": {"code": code, "phase": phase, "text": msg, "message": msg,
                                  "message_id": "x11.driver.native_build", "next_step": None,
                                  "details": {}}}, f"{case} refusal JSON")
        require((row["code"], row["stage"]) == (code, phase), f"{case}: rejection diagnosis differs")
        same(row["after"], row["before"], f"{case}: old ELF, identity, cache and residue protection")
    result = None
    if traced:
        result = verify_trace(files, row, manifest, run, summary, prefix, scripts, parsed, linker_pids)
    return result


def verify_validation(files):
    report = parse(files["validation.json"])
    same(set(report), {"commands", "git_status", "head", "regression_tests"}, "validation fields")
    same(report["regression_tests"], REGRESSION_TESTS, "validation regression test counts")
    same(report["head"], HEAD, "gate HEAD")
    same(report["git_status"], ["?? .codex-tmp/", f"?? {ASSET}/"], "gate status")
    same(set(report["commands"]), set(GATES), "gate set")
    for name, command in GATES.items():
        docs = name.startswith("check:")
        same(report["commands"][name], {"argv": command, "exit": int(name == "new-evidence-diff-check"),
                                       "stdout": "通过：未发现 A0 规则问题。\n" if docs else "",
                                       "stderr": f"$ bun tools/repo-check/src/cli.ts {name.split(':')[1]}\n" if docs else ""},
             f"{name} gate")


def verify_rustc_version(build, warmup):
    prepared = build["version_probes"]["rustc"]["stdout"]
    require(prepared.splitlines().count(f"host: {prepare.RUST_TARGET}") == 1,
            "prepared rustc host differs from the x86_64 candidate")
    same(prepared.partition("\n")[0] + "\n", warmup["rustc"]["stdout"], "prepared and warmup rustc version")
    recorded = checks.archived_capture()["prepare"]["build"]["version_probes"]["rustc"]["stdout"]
    same(prepared, recorded, "fixed rustc -vV output")


def verify_receipt(receipt, *, raw=False, offline=False, skip_status=False):
    require(__debug__, "verification requires Python without optimization")
    files = checks.read_receipt(receipt)
    summary = parse(files["summary.json"])
    expected_fields = {
        "schema_version", "batch", "complete", "head", "checkout_head", "checkout_path",
        "branch", "platform", "platform_family", "kernel", "distribution", "python", "bun_path",
        "bun", "run_dir", "archive", "cli_archive", "cli_dependencies", "prepare", "core_after",
        "fixed_materials", "warmup", "warmup_env", "leaf_compile", "fixture_source",
        "fixture_scripts", "fixture_scripts_archive", "case_specs", "identity_records",
        "witness", "fixture_rows", "source_path", "source_sha256", "source_blobs", "limits",
        "budget_policy", "measurement", "records", "not_run", "cleanup", "artifacts",
        "supporting_artifacts",
    }
    same(set(summary), expected_fields if raw else expected_fields | PUBLICATION_FIELDS, "summary fields")
    require(len(files["summary.json"]) > 0 and sum(map(len, files.values())) < prepare.MAX_EVIDENCE,
            "receipt must total less than 1 MiB")
    same([summary[key] for key in ("schema_version", "batch", "head", "checkout_head", "branch", "complete")],
         [probe.SCHEMA, BATCH, HEAD, HEAD, "codex/23a-ollvm-probe", True],
         "schema, batch, checkout and completion")
    run = summary["run_dir"]
    prepare.check_run_name(run)
    if raw:
        same(summary["checkout_path"], checks.checkout_wsl_path(), "raw trusted checkout path")
    require(summary["platform_family"] == "wsl-linux-x86_64" and summary["platform"].startswith("Linux-")
            and "microsoft" in summary["kernel"].lower() and "wsl2" in summary["kernel"].lower()
            and "Ubuntu 26.04" in summary["distribution"] and re.fullmatch(r"\d+\.\d+\.\d+", summary["python"])
            and summary["bun"] == "1.4.5" and summary["bun_path"] == prepare.BUN, "WSL environment differs")
    verify_indexes(files, summary, raw)
    git_state = verify_checkout(skip_status)
    same(summary["not_run"], probe.NOT_RUN, "not_run")
    same(summary["limits"], probe.common.LIMITS, "resource limits")
    same(summary["measurement"], probe.common.MEASUREMENT, "measurement")
    same(summary["budget_policy"], probe.common.BUDGET_POLICY, "build budget policy")
    manifest, build, candidate = checks.check_build(files, summary)
    same(summary["core_after"], build["core"], "post-capture candidate core")
    if CAPTURE_CORE is not None:
        if build["core"]["sha256"] == CAPTURE_CORE["sha256"]:
            same((build["core"]["bytes"], sha(candidate)),
                 (CAPTURE_CORE["bytes"], CAPTURE_CORE["candidate_manifest_sha256"]),
                 "known candidate core size and manifest")
    checks.check_fixed(summary, manifest, candidate, summary["prepare"]["inventory_base_bytes"])
    checks.check_warmup(summary, manifest)
    verify_rustc_version(build, summary["warmup"])
    verify_sources(summary)
    scripts, parsed, prefix = verify_fixtures(files, summary, manifest)
    old_base = parse(checks.blob(f"{PREVIOUS}/baseline.identity.json"))
    base = old_base | {"core_sha256": build["core"]["sha256"]}
    identities = expected_identities(base, scripts, prefix)
    rows = summary["records"]
    same([row["case"] for row in rows], list(probe.CASES), "CLI case order")
    same(rows[0]["before"], {"exe": None, "cache": {}, "residue": []}, "initial state")
    for last, row in zip(rows, rows[1:]):
        same(last["after"], row["before"], "publication state chain")
        require(last["epoch_end_ns"] <= row["epoch_start_ns"], "case epoch windows overlap")
    identity_payloads, success_payloads = {}, {}
    for group in GROUPS:
        payload = decode_gz_b64(files[f"{group}.identity.json.gz.b64"], f"{group} identity")
        require(payload.endswith(b"\n") and payload.count(b"\n") == 1, f"{group}: identity line differs")
        identity_bytes = payload[:-1]
        identity = parse(identity_bytes)
        require(identity_bytes == canonical(identity), f"{group}: noncanonical identity")
        same(identity, identities[group], f"{group} full identity")
        identity_payloads[group] = identity_bytes
        key = sha(identity_bytes)
        record_name = f"{group}.identity.json.gz.b64"
        same(summary["identity_records"][record_name],
             {"bytes": len(payload), "sha256": sha(payload),
              "encoded_gzip_base64_bytes": len(files[record_name])},
             f"{group} identity archive metadata")
        success_data = decode_gz_b64(files[f"{group}.success.json.gz.b64"], f"{group} success")
        require(success_data.endswith(b"\n") and success_data.count(b"\n") == 1,
                f"{group}: success line differs")
        success_bytes = success_data[:-1]
        success = parse(success_bytes)
        require(success["domain"] == DOMAIN and success["key"] == key and success["success"] is True
                and success["map_sha256"] is None and success["identity"] == identity
                and checks.digest_hex(success["exe_sha256"]),
                f"{group}: success cache record differs")
        success_payloads[group] = success_bytes
        expected_success = canonical({"domain": DOMAIN, "exe_sha256": success["exe_sha256"],
                                     "identity": identity, "key": key, "map_sha256": None,
                                     "success": True}) + b"\n"
        same(success_data, expected_success, f"{group} success cache bytes")
        same(summary["identity_records"][f"{group}.success.json.gz.b64"],
             {"bytes": len(success_data), "sha256": sha(success_data),
              "encoded_gzip_base64_bytes": len(files[f"{group}.success.json.gz.b64"])},
             f"{group} success archive metadata")
    same(set(summary["identity_records"]),
         {f"{group}.{suffix}.json.gz.b64" for group in GROUPS for suffix in ("identity", "success")},
         "identity record set")
    creation_windows = {group: (rows[probe.CASES.index(GROUP_MISS[group])]["epoch_start_ns"],
                                rows[probe.CASES.index(GROUP_MISS[group])]["epoch_end_ns"])
                        for group in GROUPS}
    for group, miss_case in GROUP_MISS.items():
        miss = rows[probe.CASES.index(miss_case)]
        require(miss["exit"] == 0 and miss["case"] == miss_case, f"{group}: creating miss differs")
    exe_by_group, exe_bytes_by_group = {}, {}
    for row in rows:
        if row["exit"] == 0:
            group = probe.case_group(row["case"])
            observed = row["publication"]
            require(observed is not None and observed["identity_sha256"] == sha(identity_payloads[group]),
                    f"{row['case']}: publication identity differs")
            if group in exe_by_group:
                same((observed["sha256"], observed["bytes"]),
                     (exe_by_group[group], exe_bytes_by_group[group]),
                     f"{group} stable ELF identity")
            else:
                exe_by_group[group] = observed["sha256"]
                exe_bytes_by_group[group] = observed["bytes"]
    require(set(exe_by_group) == set(GROUPS), "missing published group")
    # Witness checks.
    witness_expected = {}
    for row in rows:
        case = row["case"]
        base_name = case[:-4] if case.endswith("-hit") else case
        group = probe.case_group(case)
        identity = identities[group] if row["exit"] == 0 else None
        witness_expected[case] = expected_witness(case, identity, probe.case_spec(case), parsed)
        same(row["witness"], witness_expected[case], f"{case} witness")
    same(summary["witness"], witness_expected, "summary witness mapping")
    present, active, latest = set(), None, None
    traces, elf_sizes = {}, dict(ELF_SIZES)
    for index, row in enumerate(rows):
        case = row["case"]
        group = probe.case_group(case)
        base_name = case[:-4] if case.endswith("-hit") else case
        before_groups = tuple(g for g in GROUPS if g in present)
        before_active, before_latest = active, latest
        verify_snapshot(row["before"], before_groups, before_active, identities, creation_windows,
                        exe_by_group, exe_bytes_by_group, success_payloads, before_latest)
        if base_name in probe.OVER:
            after_present, after_active, after_latest = set(present), active, latest
        elif case.endswith("-hit"):
            require(group in present, f"{case}: hit before miss")
            after_present, after_active, after_latest = set(present), group, latest
        else:
            require(group not in present, f"{case}: duplicate miss")
            after_present, after_active, after_latest = present | {group}, group, group
        verify_snapshot(row["after"], tuple(g for g in GROUPS if g in after_present), after_active,
                        identities, creation_windows, exe_by_group, exe_bytes_by_group,
                        success_payloads, after_latest)
        trace = verify_case(files, row, manifest, run, identities, creation_windows, exe_by_group,
                            exe_bytes_by_group, success_payloads, parsed, scripts, summary, prefix)
        if row["exit"] == 0:
            observed = row["publication"]
            size = (observed["bytes"], observed["gzip_base64_bytes"])
            same(size, elf_sizes.setdefault(observed["sha256"], size),
                 f"{case}: ELF length and gzip+base64 size for the same SHA-256")
        if trace is not None:
            traces[case] = trace
        present, active, latest = after_present, after_active, after_latest
    checks.check_cleanup(files, summary)
    if not raw:
        # The single search root is probed for .so before .a. Explicit files
        # outside it are charged once per ancestor, and each script edge once.
        startup = manifest["link_inputs_before"] + manifest["link_inputs_after"]
        ancestors = sum(len(PurePosixPath(path).parents) for path in startup + [f"{run}/{probe.SCRIPT_REL}"])
        native_lookups = sum(1 + name.endswith(".a") for name in prepare.NATIVE_INPUTS)
        same(summary["graph_lookups_per_pass"], {
            case: ancestors + native_lookups + witness_expected[case]["total_script_references"]
            for case in probe.EXACT
        }, "graph lookups per pass")
        same(summary["regression_tests"], REGRESSION_TESTS, "summary regression test counts")
        verify_validation(files)
        same(capture_digest(summary), CAPTURE_SHA256, "trusted published capture digest")
    live = checks.check_live(summary, offline)
    if live["status"] == "ok":
        same(probe.cli_dependencies(), summary["cli_dependencies"], "live CLI dependency trees")
        linker, alias = fixed_linker_paths(manifest)
        same(Path(linker).resolve(), Path(alias), "live fixed linker alias")
        live["cli_dependency_trees_hashed"] = len(summary["cli_dependencies"])
    return {"status": "ok", "batch": BATCH, "mode": "raw-capture" if raw else "publication",
            "head": HEAD, "cases": len(rows), "artifacts_hashed": len(summary["artifacts"]),
            "support_hashed": len(summary["supporting_artifacts"]),
            "receipt_bytes": sum(map(len, files.values())), "traces": traces,
            "core_sha256": build["core"]["sha256"],
            "identities": {group: sha(identity_payloads[group]) for group in GROUPS},
            "exe_sha256": exe_by_group, "git_worktree": git_state, "live": live}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    parser.add_argument("--raw-capture", action="store_true")
    parser.add_argument("--offline-only", action="store_true")
    parser.add_argument("--skip-git-status", action="store_true")
    args = parser.parse_args()
    result = verify_receipt(args.receipt.absolute(), raw=args.raw_capture,
                            offline=args.offline_only, skip_status=args.skip_git_status)
    print(prepare.json_bytes(result).decode(), end="")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, ArithmeticError, IndexError, zlib.error,
            subprocess.SubprocessError) as error:
        sys.exit(f"verify: {error}")
