"""Compare the B5-0 review artifacts with each other and the checkout."""

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib
from urllib.parse import unquote


ENTRY = Path(__file__).resolve().parents[1]
ROOT = ENTRY.parents[4]
DOC = ROOT / "docs/DevDocs"
CONTRACT = DOC / "20o-b5-0-freeze.md"
PLAN = DOC / "20o-b5-numeric-libraries-plan.md"


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def markdown_links():
    start = [CONTRACT, PLAN, *ENTRY.rglob("*.md")]
    index = DOC / "README.md"
    index_row = next(line for line in index.read_text(encoding="utf-8").splitlines() if line.startswith("| 20O-B5 |"))
    documents = [(path, path.read_text(encoding="utf-8")) for path in start]
    documents.append((index, index_row))
    count = 0
    for source, document in documents:
        for link in re.findall(r"\]\(([^ )]+)\)", document):
            if "://" in link:
                continue
            path, _, anchor = unquote(link).partition("#")
            target = (source.parent / path).resolve() if path else source
            assert target.is_file(), (source, link)
            if anchor:
                headings = re.findall(r"^#+ (.+)$", target.read_text(encoding="utf-8"), re.M)
                slugs = [re.sub(r"[^\w -]", "", heading.lower()).replace(" ", "-") for heading in headings]
                assert anchor in slugs, (target, anchor)
            count += 1
    print(f"local_markdown_links={count}")


def scope_and_baseline(receipt):
    command = ["cmd", "/c", "git"] if os.name == "nt" else ["git"]
    for args in [
        ["rev-parse", "HEAD"],
        ["status", "--porcelain=v1", "-z", "--untracked-files=all"],
        ["diff", "--check", "HEAD"],
        ["diff", "--exit-code", "HEAD", "--", "core/rust", "stdlib", "docs/UseDocs",
         "docs/module-registry.json", "tests", ".github"],
    ]:
        result = subprocess.run(command + args, check=True, capture_output=True, cwd=ROOT)
        output = result.stdout.decode()
        if args[0] == "rev-parse":
            assert output.strip() == receipt["baseline"]["commit"]
        if args[0] == "status":
            allow = {CONTRACT, PLAN, DOC / "README.md"}
            changed = [ROOT / item[3:] for item in output.rstrip("\0").split("\0")]
            assert all(path in allow or path.is_relative_to(ENTRY) for path in changed), changed
        print("$ " + " ".join(command + args))
        if output:
            print(output.replace("\0", "\n").rstrip())
        print("[exit 0]")

    handoff = read_json(ROOT / receipt["baseline"]["b4_handoff"]["path"])
    assert handoff["status"] == "restricted" and handoff["b5_started"] is False
    for field, value in handoff["versions"].items():
        assert receipt["baseline"][field] == value, field
    for path, expected in [
        ("core/rust/Cargo.lock", handoff["source"]["core_lock_sha256"]),
        ("tests/benchmarks/Cargo.lock", handoff["source"]["benchmark_lock_sha256"]),
    ]:
        assert hashlib.sha256((ROOT / path).read_bytes()).hexdigest() == expected, path
    print("product_locks_match_b4=true")


def numeric_contract(freeze):
    document = CONTRACT.read_text(encoding="utf-8")
    signatures = [
        export["signature"] for module in freeze["modules"] for export in module["exports"]
    ]
    assert signatures == re.findall(r"^\| `([^`\n]+\) -> [^`\n]+)` \|", document, re.M)
    assert len(signatures) == 35
    errors = set(freeze["errors"])
    tabular_codes = set(re.findall(
        r"X(?:04-TYPE|06-RUNTIME|09-DRIVER)-\d+|STATISTICS_[A-Z_]+",
        document.split("| 错误身份 | 类别与触发 |")[1].split("先完成静态签名检查。")[0],
    ))
    assert errors == tabular_codes
    for module in freeze["modules"]:
        assert module["capability_mask"] == 0
        assert all(set(export["additional_errors"]) <= errors for export in module["exports"])
    for limit in freeze["limits"]:
        assert limit["error"] is None or limit["error"] in errors
        assert any(text in document for text in (str(limit["max"]), f'{int(limit["max"]):,}'))
    algorithm = freeze["modules"][3]["contract"]
    host = (ENTRY / "logs/windows.log").read_text(encoding="utf-8")
    assert re.findall(r"^R seed=0 draw=\d state=\w+ word=(\w+)", host, re.M)[:4] == (
        freeze["vectors"]["random"]["seed_zero_first_four_word_hex"]
    )
    assert all(algorithm[field] in document for field in (
        "algorithm_version", "increment_hex", "first_multiplier_hex", "second_multiplier_hex"
    ))
    print(f"signatures={len(signatures)} errors={len(errors)} limits={len(freeze['limits'])}")


def dependencies_and_tutorials():
    dependencies = read_json(ENTRY / "probe/dependencies.json")["packages"]
    locks = [ENTRY / "probe/Cargo.lock", ROOT / "core/rust/Cargo.lock", ROOT / "tests/benchmarks/Cargo.lock"]
    for path in locks:
        packages = tomllib.loads(path.read_text(encoding="utf-8"))["package"]
        locked = {(item["name"], item["version"]): item.get("checksum") for item in packages}
        assert all(locked[(item["name"], item["version"])] == item["checksum"] for item in dependencies), path
    matrix = read_json(ENTRY / "tutorials.json")
    for tutorial in matrix["examples"]:
        body = (ENTRY / tutorial["tutorial"]).read_bytes()
        snippets = re.findall(rb"```(?:xiao|text)\n(.*?)```", body, re.S)
        assert snippets == [(ENTRY / tutorial[field]).read_bytes() for field in ("source", "stdout")], tutorial["module"]
    assert len(matrix["examples"]) == 4
    syntax = (ENTRY / "logs/tutorial-syntax.log").read_text(encoding="utf-8")
    assert syntax.count("diagnostics=0") == 8
    assert syntax.rstrip().endswith("[exit 0]")
    for name in ("docs", "layout", "macos-cross-check", "reference"):
        contents = (ENTRY / f"logs/{name}.log").read_text(encoding="utf-8")
        assert contents.rstrip().endswith("[exit 0]"), name
    print(f"locked_packages={len(dependencies)} tutorial_pairs=4 parser_runs=8")


if __name__ == "__main__":
    receipt = read_json(ENTRY / "closeout.json")
    scope_and_baseline(receipt)
    markdown_links()
    numeric_contract(read_json(ENTRY / "freeze.json"))
    dependencies_and_tutorials()
