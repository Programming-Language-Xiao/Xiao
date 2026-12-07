"""离线复算 B8-0 冻结、供应链、教程、构建证据及仓库范围。"""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib
import zipfile

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
TARGETS = {
    "x86_64-pc-windows-msvc": ("4d5a", "native"),
    "x86_64-unknown-linux-gnu": ("7f454c46", "native"),
    "aarch64-apple-darwin": ("cffaedfe", "cross-link"),
}


def check(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def git(*args):
    command = ["cmd.exe", "/d", "/c", "git"] if os.name == "nt" else ["git"]
    return subprocess.run(command + list(args), cwd=REPO, capture_output=True, check=True).stdout


def local_links(document):
    for target in re.findall(r"\]\(([^ )]+)\)", document.read_text(encoding="utf-8")):
        path = target.split("#", 1)[0]
        if path and "://" not in path:
            check((document.parent / path).exists(), f"{document.name} 链接缺失 {target}")


def verify_freeze(freeze):
    check(freeze["schema_version"] == 1 and freeze["stage"] == "B8-0", "冻结版本不符")
    check(freeze["status"] == "pending_central_signoff", "冻结状态不符")
    check(not freeze["product_implementation_authorized"] and not freeze["independent_review_completed"],
          "产品授权或独立审阅状态不符")
    check(set(freeze["plan_items"]) == {str(i) for i in range(1, 16)}, "规划编号不齐")
    for references in freeze["plan_items"].values():
        check(references and all(ref in freeze or (HERE / ref).is_file() for ref in references),
              f"计划映射未落件 {references}")

    contract = (HERE / freeze["contract"]).read_text(encoding="utf-8")
    check(freeze["protocol"]["version"] == "HTTP/1.1" and {9110, 9112} <= set(freeze["protocol"]["rfc"]),
          "协议版本不符")
    check(freeze["protocol"]["methods"] == ["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"],
          "方法白名单不符")
    check(not freeze["framing"]["transfer_encoding"]["with_content_length"]
          and freeze["framing"]["content_length"]["count_max"] == 1
          and not freeze["framing"]["chunk"]["trailer_fields"], "framing 唯一性不符")
    check(freeze["message"]["representation"] == "whole_materialization"
          and freeze["limits"]["bytes"]["body"] == 262144
          and freeze["limits"]["bytes"]["header_block"] == 16384, "物化上限不符")
    quotas = freeze["limits"]["counts"]
    check(quotas["client_normalized_host_connections"] == quotas["server_connections_peer_ip"],
          "每主机和对端 IP 的连接配额不符")
    connections = {
        "connection": 1,
        "client_normalized_host_or_server_peer_ip": quotas["client_normalized_host_connections"],
        "process": quotas["client_active_global"] + quotas["server_connections_global"],
    }
    in_flight = {
        scope: {"head": count * freeze["limits"]["bytes"]["header_block"],
                "body": count * freeze["limits"]["bytes"]["body"]}
        for scope, count in connections.items()
    }
    check(freeze["limits"]["in_flight_bytes_per_direction"] == in_flight, "在途头和体汇总上限不符")
    check(freeze["client"]["redirects"] == freeze["client"]["automatic_retries"] == 0, "跳转或重试不符")
    check(freeze["server"]["default_address"] == "127.0.0.1"
          and freeze["server"]["per_connection_requests"] == 1
          and not freeze["server"]["tls"] and freeze["tls"]["alpn"] == "http/1.1", "服务端或 TLS 范围不符")
    candidate_errors = set(freeze["errors"]["candidate"])
    established_errors = set(freeze["errors"]["existing"].values())
    cases = freeze["negative_cases"]
    check(len({case["id"] for case in cases}) == len(cases) >= 11, "负例编号不齐")
    for case in cases:
        check(case["conditions"] and case["error"] in candidate_errors | established_errors, f"无效负例 {case}")

    capability = freeze["capability"]
    check(capability["bits"] == {"network": 3, "clock": 1, "crypto": 8}
          and capability["default_mask"] == 0x7f and capability["known_mask"] == 0x1ff
          and capability["archive_index_field"] == 16 and not capability["new_bits"]
          and capability["denial_host_effects"] == 0, "能力或归档字段不符")
    check(set(["DNS", "socket", "bind", "connect", "accept", "flow_read", "flow_write"])
          <= set(capability["must_precede"]), "能力检查点缺项")
    api = freeze["api"]
    check([row["id"] for row in api] == list(range(160, 179)), "候选 intrinsic 编号不符")
    check(len({row["name"] for row in api}) == len(api), "候选入口重名")
    for entry in api:
        params = ", ".join(f"{parameter['type']} {parameter['name']}" for parameter in entry["parameters"])
        signature = f"{entry['name']}({params}) -> {entry['returns']}"
        mask = sum(1 << capability["bits"][name] for name in entry["capabilities"])
        check(f"\x60{signature}\x60" in contract and entry["effects"] and entry["result"]
              and entry["abi_symbol"] == f"xiao_runtime_http_{entry['name']}"
              and entry["capability_mask"] == mask, f"接口对账失败 {signature}")
    entry_by_name = {entry["name"]: entry for entry in api}
    check(entry_by_name["request"]["capabilities"] == ["network"]
          and entry_by_name["request_tls"]["capabilities"] == ["network", "clock", "crypto"],
          "请求位或检查顺序不符")
    carrier = freeze["carrier"]
    check(carrier["base"] == {"runtime_abi": "1.24", "generator": 32}
          and carrier["candidate"] == {"runtime_abi": "1.25", "generator": 33}
          and carrier["tombstones"] == [100] and carrier["c_slot_bytes"] == 16
          and [handle["abi_tag"] for handle in carrier["handles"]] == [27, 28, 29, 30],
          "载体身份或墓碑不符")
    check(freeze["dependencies"]["approved_product_dependency"] is None
          and freeze["review"]["state"] == "pending_independent_review", "依赖或审阅状态提前升级")


def verify_candidates(record):
    check(record["schema_version"] == 1 and record["status"] == "pending_central_signoff"
          and not record["product_approved"], "候选状态不符")
    check(set(record["candidates"]) == {"hyper", "actix-http"}
          and record["preferred_for_exploration"] == "hyper", "候选集合不符")
    for field in ("raw_probe_log", "supply_archive"):
        archive = record[field]
        check(sha((HERE / archive["path"]).read_bytes()) == archive["sha256"], f"归档摘要不符 {field}")

    with zipfile.ZipFile(HERE / record["raw_probe_log"]["path"]) as raw:
        for attempt_id, attempt in record["attempts"].items():
            run = json.loads(raw.read(attempt["receipt"]))
            commands = {command["name"]: command for command in run["commands"]}
            check({key: value["exit"] for key, value in commands.items()} == attempt["exit"],
                  f"原始退出码不符 {attempt_id}")
            check(sha(raw.read(attempt["source_member"])) == run["inputs"]["src/main.rs"],
                  f"探针源码不符 {attempt_id}")
            check(run["lock_after"] == run["inputs"]["Cargo.lock"]
                  and all("--locked" in commands[command]["argv"] for command in ("build", "metadata", "features")),
                  f"命令未锁定或锁变化 {attempt_id}")
            for label in commands:
                for channel in ("stdout", "stderr"):
                    raw.getinfo(f"attempts/{attempt_id}/{label}.{channel}.log")

        locked = set()
        for name, entry in record["candidates"].items():
            lock_data = (HERE / entry["lock"]).read_bytes()
            manifest_data = (HERE / entry["manifest"]).read_bytes()
            check(sha(lock_data) == entry["lock_sha256"]
                  and sha(manifest_data) == entry["manifest_sha256"], f"锁或清单摘要不符 {name}")
            deps = tomllib.loads(manifest_data.decode())["dependencies"]
            check(deps == entry["direct_dependencies"]
                  and deps[name]["version"] == "=" + entry["version"]
                  and deps[name]["default-features"] is False, f"直依赖固定不符 {name}")
            packages = {f"{p['name']}-{p['version']}": p for p in tomllib.loads(lock_data.decode())["package"]
                        if "source" in p}
            check(set(packages) == set(entry["registry_packages"])
                  and entry["package"] in packages, f"候选锁闭包不符 {name}")
            for key, package in packages.items():
                check(package["checksum"] == record["packages"][key]["sha256"], f"发行包摘要不符 {key}")
            locked.update(packages)
            check(set(entry["targets"]) == set(TARGETS), f"平台矩阵不完整 {name}")
            for target, platform in entry["targets"].items():
                prefix, mode = TARGETS[target]
                attempt_id = platform["attempt"]
                run = json.loads(raw.read(record["attempts"][attempt_id]["receipt"]))
                exits = record["attempts"][attempt_id]["exit"]
                check(run["target"] == target and run["candidate"] == name and run["mode"] == mode
                      and platform["mode"] == mode and exits["build"] == platform["build_exit"] == 0
                      and exits["metadata"] == exits["features"] == 0, f"未取得平台链接证据 {attempt_id}")
                check(run["binary"] == platform["binary"] and run["binary"]["magic"].startswith(prefix)
                      and run["tools"] == platform["tools"] and set(run["tools"]) == {"rustc", "cargo"},
                      f"二进制或工具身份不符 {attempt_id}")
                check(run["inputs"]["Cargo.lock"] == entry["lock_sha256"]
                      and run["inputs"]["Cargo.toml"] == entry["manifest_sha256"]
                      and run["inputs"]["src/main.rs"] == sha((HERE / entry["source"]).read_bytes()),
                      f"平台实际探针输入不符 {attempt_id}")
                metadata = json.loads(raw.read(f"attempts/{attempt_id}/metadata.stdout.log"))
                by_id = {p["id"]: p for p in metadata["packages"]}
                features = {
                    f"{by_id[n['id']]['name']}-{by_id[n['id']]['version']}": n["features"]
                    for n in metadata["resolve"]["nodes"] if by_id[n["id"]]["source"]
                }
                check(features == platform["package_features"] and set(features) <= set(packages)
                      and features[entry["package"]] == deps[name].get("features", []),
                      f"实际 feature 闭包不符 {attempt_id}")
                check(not any(key.startswith(("h2-", "rustls-", "flate2-")) for key in features),
                      f"意外启用协议、TLS 或解压 feature {attempt_id}")
                check(platform["smoke_exit"] == exits.get("smoke"), f"烟测证据不符 {attempt_id}")
                if mode == "cross-link":
                    file_info = raw.read(f"attempts/{attempt_id}/file.stdout.log")
                    check(b"Mach-O 64-bit arm64 executable" in file_info and "smoke" not in exits
                          and exits["clang-version"] == exits["ld64-version"] == 0 and run["sdk"],
                          f"macOS 交叉链接或执行口径不符 {attempt_id}")
                elif name == "hyper":
                    check(exits["smoke"] == 0, f"Hyper 本机烟测未通过 {attempt_id}")
                else:
                    stderr = raw.read(f"attempts/{attempt_id}/smoke.stderr.log")
                    check(exits["smoke"] == 101 and b"spawn_local" in stderr, f"Actix 限制证据不符 {attempt_id}")

    check(locked == set(record["packages"]), "许可证归档与候选锁不一致")
    with zipfile.ZipFile(HERE / record["supply_archive"]["path"]) as supply:
        for key, pack in record["packages"].items():
            index = json.loads(supply.read(f"index/{key}.json"))
            manifest = tomllib.loads(supply.read(f"manifests/{key}.toml").decode())["package"]
            check(index["cksum"] == pack["sha256"] and index["vers"] == pack["version"]
                  and not index["yanked"] and pack["yanked"] is False, f"registry 索引身份不符 {key}")
            check(manifest.get("license") == pack["license"] and manifest.get("license-file") == pack["license_file"],
                  f"许可证声明不符 {key}")
            fallback = pack.get("upstream_license_fallback", {}).get("licenses", {})
            licenses = pack["licenses"] | {path: item["sha256"] for path, item in fallback.items()}
            check(licenses, f"缺许可证原文 {key}")
            for path, digest in licenses.items():
                check(sha(supply.read(path)) == digest, f"许可证原文摘要不符 {path}")


def verify_advisories(advisories, candidates):
    check(advisories["schema_version"] == 1 and set(advisories["scans"]) == set(candidates["candidates"]),
          "公告扫描矩阵不符")
    check(len(advisories["rustsec"]["commit"]) == 40 and len(advisories["rustsec"]["tool_sha256"]) == 64,
          "RustSec 快照或工具身份不符")
    for name, entry in advisories["scans"].items():
        source = candidates["candidates"][name]
        check(entry["lock"] == source["lock"] and entry["lock_sha256"] == source["lock_sha256"],
              f"公告扫描锁身份不符 {name}")
        for path, digest in entry["raw"].items():
            check(sha((HERE / path).read_bytes()) == digest, f"公告扫描原件不符 {path}")
        raw = load(HERE / "logs" / f"rustsec-{name}.json")
        check(entry["exit"] == 0 and entry["vulnerabilities"] == raw["vulnerabilities"]["count"] == 0
              and entry["warnings"] == raw["warnings"] == {} and not raw["settings"]["ignore"]
              and raw["database"]["advisory-count"] == advisories["rustsec"]["advisories_loaded"]
              and entry["packages_including_probe"] == raw["lockfile"]["dependency-count"]
              == len(source["registry_packages"]) + 1, f"RustSec 回执不符 {name}")
        ghsa = entry["github_exact_query"]
        check(ghsa["status"] == 200 and not ghsa["more_pages"] and not ghsa["result_ids"],
              f"GitHub 精确查询证据不符 {name}")


def verify_tutorials(freeze):
    fixtures_path = HERE / freeze["tutorials"]["fixtures"]
    fixtures = load(fixtures_path)
    page = (fixtures_path.parent / fixtures["draft"]).read_bytes()
    check(b"status: planned\n" in page and fixtures["network"] == "isolated-loopback-only"
          and fixtures["status"] == "source_and_golden_frozen_execution_pending", "教程阶段不符")
    check(len(fixtures["examples"]) == 3 and set(fixtures["targets"]) == set(TARGETS)
          and set(fixtures["backend_modes"]) == {"vm", "native-O0", "native-O3"}, "教程矩阵不符")
    for example in fixtures["examples"]:
        name = example["id"]
        source = (fixtures_path.parent / example["source"]).read_bytes()
        stdout = (fixtures_path.parent / example["expected_stdout"]).read_bytes()
        dual = source.replace(b"import std.", b"import stdlib.").replace(b"from std.", b"from stdlib.")
        check(example["source_std_sha256"] == sha(source) and example["source_stdlib_sha256"] == sha(dual)
              and example["expected_stdout_sha256"] == sha(stdout), f"教程源码或黄金摘要不符 {name}")
        for marker, language, payload in [("source", "xiao", source), ("stdout", "text", stdout)]:
            begin = f"<!-- {name}-{marker} -->\n\x60\x60\x60{language}\n".encode()
            check(b"\r" not in payload and payload.endswith(b"\n")
                  and begin + payload + b"\x60\x60\x60\n" in page, f"教程页与夹具字节不符 {name}")
        case = example["case"]
        check(case["bind"] == "127.0.0.1:0" and case["request"]["target"] == "/hello"
              and example["expected_exit"] == 0 and example["expected_stderr_utf8"] == "",
              f"教程隔离或退出身份不符 {name}")
        mask = 0x28
        if case["uri_argv_0"]:
            mask |= 0x04
        if case["tls"]:
            mask |= 0x102
            check(case["tls"]["alpn"] == freeze["tls"]["alpn"] and case["tls"]["resolver"]
                  == {case["tls"]["dns_name"]: ["127.0.0.1"]}, "TLS 夹具网络条件不符")
            for file in case["tls"]["certificate_files"]:
                check(sha((REPO / file["repo_path"]).read_bytes()) == file["sha256"],
                      f"B7 测试证书摘要不符 {file['repo_path']}")
        check(example["capabilities"] == mask, f"教程最小掩码不符 {name}")


def verify_scope(freeze):
    baseline = freeze["baseline"]
    for role in ("b2c", "b3", "b7"):
        entry = baseline[role]
        check(git("show", "-s", "--format=%T", entry["head"]).decode().strip() == entry["tree"],
              f"前置源码树不符 {role}")
    check(git("show", "-s", "--format=%T", baseline["head"]).decode().strip() == baseline["tree"],
          "B8-0 基线源码树不符")
    normalized = baseline["product_file_lf_sha256"]
    for path, digest in baseline["product_file_sha256"].items():
        raw = (REPO / path).read_bytes()
        check(sha(raw) == digest or sha(raw.replace(b"\r\n", b"\n")) == normalized[path],
              f"产品文件摘要变化 {path}")
    raw_paths = git("diff", "--name-only", "-z", baseline["head"]) + git("ls-files", "--others", "--exclude-standard", "-z")
    candidate_prefix = HERE.relative_to(REPO).as_posix() + "/"
    contract_path = (HERE / freeze["contract"]).resolve().relative_to(REPO).as_posix()
    for path in raw_paths.decode("utf-8").split("\0"):
        check(not path or path == contract_path or path.startswith(candidate_prefix), f"冻结范围外变化 {path}")
    for document in (HERE / "README.md", HERE / freeze["contract"], HERE / freeze["tutorials"]["document"]):
        local_links(document)
    git("diff", "--check", baseline["head"])


def main():
    freeze = load(HERE / "freeze.json")
    candidates = load(HERE / "candidates.json")
    verify_freeze(freeze)
    verify_candidates(candidates)
    verify_advisories(load(HERE / "advisories.json"), candidates)
    verify_tutorials(freeze)
    verify_scope(freeze)
    print(f"B8-0 复算通过：{len(freeze['plan_items'])} 项、{len(freeze['api'])} 个签名、"
          f"{len(candidates['packages'])} 个发行包、{len(candidates['attempts'])} 轮候选记录、"
          "3 个教程黄金及产品树范围。")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, zipfile.BadZipFile, subprocess.CalledProcessError) as error:
        print(f"B8-0 复算失败：{error}", file=sys.stderr)
        sys.exit(1)
