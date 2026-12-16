#!/usr/bin/env python3
"""Independent verifier for 23C-TXN-KILL evidence (Windows/WSL).

Recomputes SHA-256 for archived logs/identities and, when --work-root is given
and the platform matches the current host, re-hashes and re-runs retained
old/new EXEs and post-kill snapshots. Never writes into product sources.
"""
import argparse
import hashlib
import json
import os
import platform
import subprocess
import sys
from pathlib import Path

P = Path
IS_WIN = os.name == "nt"
GOLDEN = b"0\n0\n1\n1\n"
DOMAIN = "xiao.obfuscation.v1"
BUDGET = "23c-128x-64MiB-300s-1GiB-v1"
MAGIC = b"XIAO-OBF-V1\0"


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha_file(path):
    path = P(path)
    if not path.is_file():
        return None
    h = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def read_json(path):
    return json.loads(P(path).read_text(encoding="utf-8"))


def embedded_identity(path):
    data = P(path).read_bytes()
    count = data.count(MAGIC)
    if count != 1:
        return {"ok": False, "reason": f"magic_count={count}"}
    at = data.index(MAGIC) + len(MAGIC)
    if len(data) < at + 8:
        return {"ok": False, "reason": "length-truncated"}
    length = int.from_bytes(data[at:at + 8], "little")
    start = at + 8
    end = start + length
    if end + 64 > len(data):
        return {"ok": False, "reason": "payload-truncated"}
    payload = data[start:end]
    digest = sha_bytes(payload)
    if data[end:end + 64] != digest.encode():
        return {"ok": False, "reason": "payload-digest"}
    try:
        identity = json.loads(payload)
    except Exception as exc:
        return {"ok": False, "reason": f"json:{exc}"}
    if identity.get("domain") != DOMAIN:
        return {"ok": False, "reason": "domain"}
    return {"ok": True, "payload": payload, "sha256": digest, "identity": identity}


class Verifier:
    def __init__(self, receipt, platform_label, work_root=None, repo=None, run_live=True):
        self.receipt = P(receipt).resolve()
        self.platform = platform_label
        self.work_root = P(work_root).resolve() if work_root else None
        self.repo = P(repo).resolve() if repo else None
        self.host_platform = "windows" if IS_WIN else "linux"
        self.can_run_live = bool(self.work_root and run_live and self.host_platform == self.platform)
        self.failures = []
        self.checks = []
        self.files_checked = 0
        self.materials_live = {}
        self.live_checks = []
        self.summary_sha256 = None

    def fail(self, message):
        self.failures.append(message)

    def check(self, condition, message, detail=None):
        entry = {"check": message, "ok": bool(condition)}
        if detail is not None:
            entry["detail"] = detail
        self.checks.append(entry)
        if not condition:
            self.fail(message if detail is None else f"{message}: {detail}")
        return bool(condition)

    def sha_log(self, rel, expected, label):
        path = self.receipt / rel
        actual = sha_file(path)
        self.files_checked += 1
        self.check(actual is not None, f"{label}: log exists {rel}")
        if actual is not None and expected is not None:
            self.check(actual == expected, f"{label}: log sha matches summary {rel}", {"expected": expected, "actual": actual})
        return path

    def check_build_log(self, build, label):
        stdout_log = build.get("stdout_log")
        stderr_log = build.get("stderr_log")
        self.check(bool(stdout_log) and bool(stderr_log), f"{label}: build log names present")
        out_path = self.sha_log(stdout_log, build.get("response", {}).get("stdout_sha256"), label)
        self.sha_log(stderr_log, None, label)
        parsed = None
        if out_path.is_file():
            try:
                parsed = json.loads(out_path.read_bytes())
            except Exception as exc:
                self.fail(f"{label}: stdout log is not JSON: {exc}")
        if parsed is not None:
            resp = build.get("response", {})
            self.check(parsed.get("type") == resp.get("type"), f"{label}: stdout log type matches summary")
            self.check(parsed.get("exit_code") == resp.get("exit_code"), f"{label}: stdout log exit_code matches summary")
            if resp.get("error"):
                err = parsed.get("error") or {}
                self.check(err.get("code") == resp["error"].get("code"), f"{label}: stdout log error code matches summary")
                self.check(err.get("phase") == resp["error"].get("phase"), f"{label}: stdout log error phase matches summary")
            if resp.get("obfuscation"):
                value = parsed.get("value") or {}
                try:
                    inner = json.loads(value.get("value", "{}"))
                except Exception:
                    inner = {}
                self.check(inner == resp["obfuscation"], f"{label}: stdout log obfuscation payload matches summary")

    def validate_identity_bytes(self, rel, expected_sha, materials, label):
        path = self.receipt / rel
        data = path.read_bytes() if path.is_file() else None
        self.files_checked += 1
        self.check(data is not None, f"{label}: identity file exists {rel}")
        if data is None:
            return None
        digest = sha_bytes(data)
        self.check(digest == expected_sha, f"{label}: identity payload sha matches expected", {"expected": expected_sha, "actual": digest})
        try:
            identity = json.loads(data)
        except Exception as exc:
            self.fail(f"{label}: identity not JSON: {exc}")
            return None
        self.check(identity.get("domain") == DOMAIN, f"{label}: identity domain")
        self.check(identity.get("config") == {"schema_version": 1, "passes": ["fla"], "seed": "1"}, f"{label}: identity config passes/seed")
        self.check(identity.get("budget_policy") == BUDGET, f"{label}: identity budget policy")
        self.check(identity.get("core_sha256") == materials.get("core_sha256"), f"{label}: identity core sha")
        self.check(identity.get("source_sha256") == materials.get("source_sha256"), f"{label}: identity source sha")
        self.check(materials.get("runtime_sha256") in json.dumps(identity.get("runtime_link_inputs", {})), f"{label}: identity binds runtime sha")
        fla = [p for p in identity.get("report", {}).get("passes", []) if p.get("pass") == "fla"]
        self.check(len(fla) == 1 and len(fla[0].get("changed_functions", [])) > 0, f"{label}: FLA changed functions recorded")
        self.check(bool(identity.get("final_ir_sha256")), f"{label}: final IR sha recorded")
        return identity

    def check_reference(self, summary):
        materials = summary.get("materials", {})
        self.check(materials.get("source_sha256") == sha_bytes(materials.get("source", "").encode()), "materials: source sha self-consistent")
        for key in ("core_sha256", "runtime_sha256", "manifest_sha256", "plugin_sha256", "opt_sha256", "clang_sha256"):
            self.check(isinstance(materials.get(key), str) and len(materials[key]) == 64, f"materials: {key} format")
        self.check(materials.get("kit_budget_policy") == BUDGET, "materials: 128x budget policy recorded")
        self.check(materials.get("bun_version") not in (None, ""), "materials: bun version recorded")
        # Live material re-hash when paths are accessible on this host.
        path_map = {
            "core_sha256": materials.get("core_path"),
            "runtime_sha256": materials.get("runtime_path"),
            "manifest_sha256": materials.get("manifest_path"),
            "plugin_sha256": materials.get("plugin_path"),
        }
        if self.platform == self.host_platform:
            for key, path in path_map.items():
                if path and P(path).is_file():
                    actual = sha_file(path)
                    self.check(actual == materials[key], f"materials live: {key} matches file", {"path": path, "expected": materials[key], "actual": actual})
                    self.materials_live[key] = actual
                else:
                    self.materials_live[key] = None
            # tool manifest digests in identity are also content-bound; verify manifest can be parsed.
            if materials.get("manifest_path") and P(materials["manifest_path"]).is_file():
                try:
                    manifest = read_json(materials["manifest_path"])
                    roles = {f["role"] for f in manifest.get("files", [])}
                    self.check({"opt", "clang", "plugin", "llvm-as", "llc"} <= roles, "materials live: manifest roles include fixed tools")
                except Exception as exc:
                    self.fail(f"materials live: manifest unreadable: {exc}")

        ref = summary.get("reference", {})
        old_sha = ref.get("expected_old_exe_sha256")
        new_sha = ref.get("expected_new_exe_sha256")
        ident_sha = ref.get("expected_identity_sha256")
        key = ref.get("expected_cache_key")
        self.check(old_sha and len(old_sha) == 64, "reference: expected old EXE sha present")
        self.check(new_sha and len(new_sha) == 64, "reference: expected new EXE sha present")
        self.check(old_sha != new_sha, "reference: old plain EXE and new obfuscated EXE bytes differ")
        self.check(ident_sha == key, "reference: cache key equals embedded identity payload sha", {"identity": ident_sha, "key": key})

        plain = ref.get("plain", {})
        self.check(plain.get("exe_sha256") == old_sha, "reference plain: exe sha equals expected old sha")
        self.check(plain.get("exe_size", 0) > 0, "reference plain: exe size positive")
        self.check(plain.get("has_obfuscation_magic") == 0, "reference plain: no obfuscation magic")
        self.check(plain.get("cache_dir_exists") is False, "reference plain: no obfuscation cache directory")
        pb = plain.get("build", {})
        self.check(pb.get("exit") == 0 and pb.get("response", {}).get("exit_code") == 0, "reference plain: build exit 0")
        self.check_build_log(pb, "reference plain")
        pr = plain.get("run", {})
        self.check(pr.get("exit") == 0 and pr.get("stdout_hex") == GOLDEN.hex() and pr.get("stderr_hex") == "", "reference plain: golden stdout/stderr/exit")
        self.files_checked += 2
        self.check((self.receipt / "reference-plain.run.stdout.log").is_file(), "reference plain: run stdout log archived")
        self.check((self.receipt / "reference-plain.run.stderr.log").is_file(), "reference plain: run stderr log archived")

        obf = ref.get("obf", {})
        self.check(obf.get("exe_sha256") == new_sha, "reference obf: exe sha equals expected new sha")
        self.check(obf.get("identity_sha256") == ident_sha, "reference obf: identity sha matches expected")
        self.check(obf.get("cache_key") == key, "reference obf: cache key matches expected")
        miss = obf.get("miss", {})
        hit = obf.get("hit", {})
        self.check(miss.get("exit") == 0 and miss.get("response", {}).get("exit_code") == 0, "reference obf miss: exit 0")
        self.check(miss.get("response", {}).get("obfuscation", {}).get("cache_hit") is False, "reference obf miss: cache_hit=false")
        self.check(miss.get("response", {}).get("obfuscation", {}).get("published") is True, "reference obf miss: published=true")
        self.check(miss.get("response", {}).get("obfuscation", {}).get("identity_sha256") == ident_sha, "reference obf miss: response identity sha")
        self.check_build_log(miss, "reference obf miss")
        self.check(hit.get("exit") == 0 and hit.get("response", {}).get("exit_code") == 0, "reference obf hit: exit 0")
        self.check(hit.get("response", {}).get("obfuscation", {}).get("cache_hit") is True, "reference obf hit: cache_hit=true")
        self.check(hit.get("response", {}).get("obfuscation", {}).get("identity_sha256") == ident_sha, "reference obf hit: response identity sha")
        self.check_build_log(hit, "reference obf hit")
        self.check(obf.get("run", {}).get("exit") == 0 and obf.get("run", {}).get("stdout_hex") == GOLDEN.hex(), "reference obf: golden run")
        self.check(obf.get("run_repeat", {}).get("exit") == 0 and obf.get("run_repeat", {}).get("stdout_hex") == GOLDEN.hex(), "reference obf hit: golden run")
        cache = obf.get("cache", {})
        self.check(cache.get("artifact_sha256") == new_sha, "reference cache: artifact sha equals new EXE sha")
        self.check(cache.get("record_identity_compact_equals_key") is True, "reference cache: record identity compact sha equals key")
        ident = self.validate_identity_bytes("reference-obf.identity.json", ident_sha, materials, "reference obf")
        if ident is not None:
            self.check(obf.get("identity_summary", {}).get("core_sha256") == materials.get("core_sha256"), "reference obf: identity summary core sha")
        self.files_checked += 2
        self.check((self.receipt / "reference-obf.run.stdout.log").is_file(), "reference obf: run stdout log archived")
        return old_sha, new_sha, ident_sha, key

    def check_stats(self, summary):
        kill_cases = [c for c in summary.get("cases", []) if c.get("kind") == "kill"]
        fault_cases = [c for c in summary.get("cases", []) if c.get("kind") == "fault"]
        stats = summary.get("summary_stats", {})
        phase_hits = {}
        for c in kill_cases:
            phase_hits[c["actual_phase"]] = phase_hits.get(c["actual_phase"], 0) + 1
        self.check(stats.get("kill_cases") == len(kill_cases), "stats: kill case count")
        self.check(stats.get("fault_cases") == len(fault_cases), "stats: fault case count")
        self.check(stats.get("phase_hits") == phase_hits, "stats: phase_hits matches cases", {"summary": stats.get("phase_hits"), "recomputed": phase_hits})
        self.check(stats.get("kill_performed") == sum(1 for c in kill_cases if c.get("kill_performed")), "stats: kill_performed count")
        self.check(stats.get("kill_missed_process_exited_before_kill") == sum(1 for c in kill_cases if c.get("process_exited_before_kill")), "stats: missed kill count")
        self.check(stats.get("half_written_or_unknown") == 0, "stats: no half-written/unknown EXE observed")
        self.check(stats.get("orphans_remaining_after_cleanup") == 0, "stats: no orphan processes remain after cleanup")
        self.check(sum(1 for c in kill_cases if c["post_kill"]["output_equals_old_plain"]) == stats.get("pre_publish_old_preserved"), "stats: pre-publish old preserved count")
        self.check(sum(1 for c in kill_cases if c["post_kill"]["output_equals_expected_new"]) == stats.get("post_publish_new_complete"), "stats: post-publish new complete count")
        self.check(sum(len(c["post_kill"]["orphan_processes_observed"]) for c in kill_cases) == stats.get("orphans_observed"), "stats: orphans observed count")
        self.check(sum(len(c["post_kill"]["orphan_cleanup_actions"]) for c in kill_cases) == stats.get("orphans_cleaned"), "stats: orphans cleaned count")

        names = {c["case"] for c in kill_cases}
        required = {"pre-staging", "staging-early", "staging-obf-opt", "staging-embedded", "staged-artifact-pre-publish",
                    "publish-window-1", "publish-window-2", "publish-window-3", "post-cache-commit"}
        if self.platform == "windows":
            required.add("job-reap-parent-kill")
        else:
            required.add("parent-pgroup-orphan")
        self.check(required <= names, "coverage: required kill cases present", {"missing": sorted(required - names)})
        fault_required = {"cache-corrupt-artifact", "cache-corrupt-record", "cache-commit-blocker"}
        if self.platform == "windows":
            fault_required.add("cache-artifact-locked")
        else:
            fault_required.add("disk-full-tmpfs")
        fault_names = {c["case"] for c in fault_cases}
        self.check(fault_required <= fault_names, "coverage: required cache fault cases present", {"missing": sorted(fault_required - fault_names)})

        # Phase coverage assertions grounded in actual observations.
        phases = set(phase_hits)
        self.check("pre-publish-pre-staging" in phases, "coverage: pre-staging kill phase observed")
        self.check("pre-publish-final-artifact-staged" in phases, "coverage: complete staged artifact pre-publish phase observed")
        staging_phases = {p for p in phases if p.startswith("pre-publish-staging") or p.startswith("pre-publish-link")}
        self.check(len(staging_phases) >= 2, "coverage: multiple pre-publish staging phases observed", {"phases": sorted(staging_phases)})
        post_new = [c for c in kill_cases if c["post_kill"]["output_equals_expected_new"]]
        self.check(len(post_new) >= 1, "coverage: post-publish kill produced complete new EXE")
        self.check(any(c["actual_phase"] in ("post-publish-pre-cache", "post-publish-cache-staging", "post-publish-cache-partial", "post-cache-commit") for c in post_new), "coverage: post-publish phase classified")
        # At least one kill actually happened before completion for key wide-window cases.
        for name in ("pre-staging", "staging-early", "staging-obf-opt", "staging-embedded", "staged-artifact-pre-publish"):
            case = next((c for c in kill_cases if c["case"] == name), None)
            self.check(case is not None and case.get("kill_performed") is True, f"coverage: {name} performed an actual kill")

    def check_kill_case(self, case, old_sha, new_sha, ident_sha, key, materials):
        name = case["case"]
        label = f"case {name}"
        self.check(case.get("status", "success") == "success", f"{label}: status success")
        self.check(case.get("kind") == "kill", f"{label}: kind kill")
        pre = case.get("kill_observed", {}).get("pre_kill") or {}
        trigger_meta = case.get("trigger_meta", {})
        phase = case.get("actual_phase")
        timeline_path = self.receipt / case.get("timeline_file", "")
        self.files_checked += 1
        self.check(timeline_path.is_file(), f"{label}: timeline exists")
        timeline = read_json(timeline_path) if timeline_path.is_file() else {"entries": []}
        entries = timeline.get("entries", [])
        self.check(len(entries) >= 1, f"{label}: timeline nonempty")
        if entries:
            self.check(entries[0]["t"] == 0.0, f"{label}: timeline starts at t=0")
            self.check(entries[0]["state"]["output"].get("sha256") == old_sha, f"{label}: timeline starts with old EXE sha")
        if case.get("kill_performed"):
            self.check(case.get("kill_method") is not None, f"{label}: kill method recorded")
            cmd = case["kill_observed"].get("kill_command") or {}
            self.check(bool(cmd.get("method")), f"{label}: kill command record present")
            if self.platform == "windows" and case.get("kill_style") != "job_parent":
                self.check("TerminateProcess" in (cmd.get("method") or "") or "taskkill" in (cmd.get("method") or ""), f"{label}: Windows kill method is tree termination")
            if self.platform == "linux":
                self.check("SIGKILL" in (cmd.get("method") or ""), f"{label}: Linux kill method SIGKILL")
        else:
            self.check(case.get("process_exited_before_kill") is True, f"{label}: non-kill case marked process-exited-before-kill")
        # Killed build logs and recorded response.
        killed = case["kill_observed"]
        self.sha_log(killed.get("killed_stdout_log", ""), killed.get("killed_stdout_sha256"), f"{label} killed stdout")
        self.sha_log(killed.get("killed_stderr_log", ""), killed.get("killed_stderr_sha256"), f"{label} killed stderr")

        post = case["post_kill"]
        out_sha = post.get("output_sha256")
        old_eq = post.get("output_equals_old_plain")
        new_eq = post.get("output_equals_expected_new")
        half = post.get("half_written_or_unknown_exe")
        self.check(post.get("output_exists") is True, f"{label}: output exists after kill")
        self.check(half is False, f"{label}: output not half-written/unknown")
        self.check(post.get("snapshot_sha256") == out_sha, f"{label}: post-kill snapshot sha equals output sha")
        if old_eq:
            self.check(out_sha == old_sha and new_eq is False, f"{label}: post-kill output equals old plain EXE sha")
            self.check(phase.startswith("pre-publish"), f"{label}: phase is pre-publish for old preserved EXE", {"phase": phase})
            self.check(post.get("identity_valid") is None, f"{label}: old plain EXE has no identity required")
            old_run = post.get("old_exe_run") or {}
            self.check(old_run.get("exit") == 0 and old_run.get("stdout_hex") == GOLDEN.hex() and old_run.get("stderr_hex") == "", f"{label}: old EXE runs golden after kill")
            self.check(post.get("new_exe_run") is None, f"{label}: no new EXE run for pre-publish case")
            cache = post.get("cache", {})
            self.check(cache.get("key_dir_exists") is False and not cache.get("complete_valid"), f"{label}: no success cache visible for pre-publish kill")
            self.check(post.get("identity_file") is None, f"{label}: no post-kill identity file for old EXE")
        elif new_eq:
            self.check(out_sha == new_sha and old_eq is False, f"{label}: post-kill output equals expected new EXE sha")
            self.check(phase.startswith("post-"), f"{label}: phase is post-publish for new complete EXE", {"phase": phase})
            self.check(post.get("identity_valid") is True, f"{label}: new EXE identity valid after kill")
            self.check(post.get("identity_sha256") == ident_sha, f"{label}: new EXE identity sha matches expected")
            self.check(post.get("identity_file") is not None, f"{label}: post-kill identity archived")
            if post.get("identity_file"):
                self.validate_identity_bytes(post["identity_file"], ident_sha, materials, f"{label} post-kill")
            new_run = post.get("new_exe_run") or {}
            self.check(new_run.get("exit") == 0 and new_run.get("stdout_hex") == GOLDEN.hex() and new_run.get("stderr_hex") == "", f"{label}: new EXE runs golden after kill")
            self.check(post.get("old_exe_run") is None, f"{label}: no old run for post-publish case")
            cache = post.get("cache", {})
            if phase == "post-cache-commit":
                self.check(cache.get("complete_valid") is True, f"{label}: post-cache-commit has complete valid cache")
            else:
                self.check(cache.get("key_dir_exists") is False and not cache.get("complete_valid"), f"{label}: cache key not visible for pre-commit post-publish kill")
            if phase == "post-publish-cache-staging":
                staging = post.get("staging", [])
                has_entry = any(
                    "cache-entry" in s.get("subdirs", []) or any(f["path"].startswith("cache-entry/") or f["path"] == "cache-entry" for f in s.get("files", []))
                    for s in staging
                )
                self.check(has_entry, f"{label}: pending cache-entry directory/file observed in stale staging")
        else:
            self.fail(f"{label}: output is neither old nor expected new")

        # Trigger observation cross-check.
        if pre.get("state"):
            tstate = pre["state"]
            t_out = tstate.get("output", {})
            if t_out.get("size") is not None:
                self.check(t_out.get("size") == post.get("output_size"), f"{label}: pre-kill output size matches post-kill")
            if tstate.get("cache") is not None:
                t_cache_has_complete = any(c.get("key") == key for c in tstate.get("cache", []))
                self.check(t_cache_has_complete == (phase == "post-cache-commit"), f"{label}: pre-kill cache visibility matches phase")
            if case.get("trigger") == "staged_artifact":
                staged = pre.get("staged_artifact") or (pre.get("state") or {}).get("staged_artifact")
                self.check(isinstance(staged, dict), f"{label}: staged artifact pre-kill observation recorded")
                if isinstance(staged, dict):
                    self.check(staged.get("exists") is True, f"{label}: staged artifact existed at kill")
                    self.check(staged.get("sha256") == new_sha, f"{label}: staged artifact sha equals expected new EXE")
                    self.check(staged.get("matches_expected_new") is True, f"{label}: staged artifact matches expected new EXE")
                    self.check(staged.get("identity_valid") is True, f"{label}: staged artifact identity valid")
        elif case.get("trigger") in ("output_changed", "cache_entry_or_output", "cache_key_published"):
            self.check(isinstance(pre, dict) and "observed" in pre, f"{label}: tight trigger observation recorded")

        # Orphan accounting.
        orphans = post.get("orphan_processes_observed", [])
        cleanup = post.get("orphan_cleanup_actions", [])
        remaining = post.get("orphan_remaining_after_cleanup", [])
        post_snapshot = post.get("orphan_post_cleanup_snapshot", [])
        self.check(remaining == [], f"{label}: no orphans after cleanup")
        self.check(post_snapshot == [], f"{label}: post-cleanup orphan snapshot empty")
        self.check(len(cleanup) >= len(orphans), f"{label}: orphan cleanup covers observed processes")
        if name == "parent-pgroup-orphan":
            samples = post.get("orphan_sample_timeline", [])
            self.check(len(samples) >= 4, f"{label}: pgkill survival samples recorded")
            self.check(post.get("orphan_processes_observed") is not None, f"{label}: pgkill orphan observation recorded")
            live_tools = (pre.get("trigger_meta") or {}).get("live_tools") if isinstance(pre, dict) else None
            self.check(bool(live_tools), f"{label}: tool process live at kill trigger recorded", {"live_tools": live_tools})
            alive_any = any(item.get("alive_tools_or_core") for item in samples)
            self.check(alive_any or len(orphans) == 0, f"{label}: pgkill samples consistent with orphan list")
            # The point of this case is to record whether Linux tool children survive parent-group kill;
            # either observed survival (cleaned by harness) or prompt natural exit is reported honestly.
        else:
            tool_orphans = [o for o in orphans if o.get("role") in ("tool", "core", "bun")]
            other_orphans = [o for o in orphans if o.get("role") not in ("tool", "core", "bun")]
            self.check(tool_orphans == [], f"{label}: no orphan tool/child processes observed for tree-kill case", {"orphans": tool_orphans, "other": other_orphans})
        if name == "job-reap-parent-kill":
            samples = post.get("orphan_sample_timeline", [])
            self.check(len(samples) >= 4, f"{label}: Job reaping samples recorded")
            live_tools = (pre.get("trigger_meta") or {}).get("live_tools") if isinstance(pre, dict) else None
            self.check(bool(live_tools), f"{label}: tool process live at parent-only kill trigger recorded", {"live_tools": live_tools})
            late = [s for s in samples if s.get("after_sec", 0) >= 0.05]
            tool_alive_samples = [s for s in late if s.get("alive_tools_or_core")]
            self.check(not tool_alive_samples, f"{label}: Windows Job reaped tool children after parent-only kill", {"alive_samples": tool_alive_samples})

        # Recovery and repeat.
        recovery = case["recovery"]
        rb = recovery["build"]
        self.check(rb.get("exit") == 0 and rb.get("response", {}).get("exit_code") == 0, f"{label}: recovery build exit 0")
        self.check_build_log(rb, f"{label} recovery")
        rec_hit = recovery.get("cache_hit")
        expected_hit = bool(post.get("cache", {}).get("complete_valid"))
        self.check(rec_hit is expected_hit, f"{label}: recovery cache_hit matches post-kill cache state", {"hit": rec_hit, "expected": expected_hit})
        self.check(recovery.get("exe_sha256") == new_sha and recovery.get("matches_reference_new") is True, f"{label}: recovery EXE sha equals expected new")
        self.check(recovery.get("identity_sha256") == ident_sha and recovery.get("identity_valid") is True, f"{label}: recovery identity matches expected")
        self.validate_identity_bytes(recovery.get("identity_file", ""), ident_sha, materials, f"{label} recovery")
        rrun = recovery.get("run") or {}
        self.check(rrun.get("exit") == 0 and rrun.get("stdout_hex") == GOLDEN.hex() and rrun.get("stderr_hex") == "", f"{label}: recovery EXE runs golden")
        self.check(recovery.get("cache_after", {}).get("complete_valid") is True, f"{label}: cache valid after recovery")
        repeat = case.get("recovery_repeat", {})
        if expected_hit:
            self.check(repeat.get("skipped") is not None, f"{label}: repeat skipped because recovery was cache hit")
        else:
            repb = repeat.get("build") or {}
            self.check(repb.get("exit") == 0 and repb.get("response", {}).get("exit_code") == 0, f"{label}: repeat build exit 0")
            self.check_build_log(repb, f"{label} repeat")
            self.check(repeat.get("cache_hit") is True, f"{label}: repeat cache_hit=true")
            self.check(repeat.get("exe_sha256") == new_sha, f"{label}: repeat EXE sha unchanged")
            rrun2 = repeat.get("run") or {}
            self.check(rrun2.get("exit") == 0 and rrun2.get("stdout_hex") == GOLDEN.hex() and rrun2.get("stderr_hex") == "", f"{label}: repeat EXE runs golden")
            # recovery miss -> repeat hit verified
            self.check(rec_hit is False and repeat.get("cache_hit") is True, f"{label}: recovery miss -> repeat hit")

        # Stale staging behavior.
        stale = case.get("stale_staging", {})
        before = stale.get("before_recovery", [])
        if before:
            for item in stale.get("unchanged_check", []):
                self.check(item.get("unchanged") is True, f"{label}: stale staging unchanged by recovery ({item.get('dir')})", item)
        # Staging dirs from kill must not be treated as successful artifacts/cache.
        self.check(post.get("cache", {}).get("key") == key, f"{label}: cache key matches reference key")

    def check_fault_case(self, case, old_sha, new_sha, ident_sha, materials):
        name = case["case"]
        label = f"fault {name}"
        fault_type = case.get("fault_type")
        extra = case.get("extra", {})
        records = case.get("records", [])
        first = records[0] if records else {}
        fb = first.get("build", {})
        self.check(fb.get("exit") is not None, f"{label}: first build recorded")
        self.check_build_log(fb, f"{label} first")
        if fault_type == "commit_blocker":
            self.check(fb.get("exit") == 0 and fb.get("response", {}).get("exit_code") == 0, f"{label}: EXE commit succeeds despite cache blocker")
            self.check(fb.get("response", {}).get("obfuscation", {}).get("cache_hit") is False, f"{label}: first is miss")
            self.check(first.get("output_sha256") == new_sha, f"{label}: blocked-cache build still produced expected new EXE")
            self.check(extra.get("cache_population_failure_ignored") is True, f"{label}: cache failure ignored flag")
            self.check(extra.get("cache_state_after_first", {}).get("key_dir_exists") is False, f"{label}: cache key absent while blocked")
            self.check(extra.get("blocker_removed") is True, f"{label}: blocker removed")
            expected_hit = False
            expected_code = expected_phase = None
        elif fault_type == "disk_full_tmpfs":
            self.check(fb.get("exit") != 0, f"{label}: disk-full build fails with nonzero exit")
            self.check(fb.get("response", {}).get("type") == "error" or "json_error" in fb.get("response", {}), f"{label}: disk-full failure reported as error or non-JSON crash")
            err = fb.get("response", {}).get("error") or {}
            self.check(err.get("code") not in (None, "X11-CLI-OBF-001"), f"{label}: build reached toolchain rather than missing-source error", {"error": err})
            self.check(extra.get("source_present_on_tmpfs") is True, f"{label}: source present on tmpfs")
            self.check((fb.get("seconds") or 0) > 5, f"{label}: build made progress before ENOSPC", {"seconds": fb.get("seconds")})
            self.check(first.get("output_sha256") == old_sha, f"{label}: old EXE bytes preserved under ENOSPC")
            self.check(extra.get("old_preserved") is True, f"{label}: old_preserved flag")
            self.check(extra.get("cache_key_visible") is False, f"{label}: no success cache key visible under ENOSPC")
            self.check(extra.get("umount_exit") == 0, f"{label}: tmpfs unmounted")
            self.check(extra.get("tmpfs_size") == "12M" and "tmpfs" in json.dumps(extra.get("mount_argv", [])), f"{label}: real tmpfs mount recorded")
            expected_hit = False
            expected_code = expected_phase = None
        else:
            expected_map = {
                "corrupt_artifact": ("X11-CLI-OBF-010", "cache-identity"),
                "corrupt_record": ("X11-CLI-OBF-010", "cache-record"),
                "locked_artifact": ("X11-CLI-OBF-003", "content-identity"),
            }
            expected_code, expected_phase = expected_map[fault_type]
            self.check(fb.get("exit") != 0, f"{label}: corrupt/locked cache rejected")
            self.check(fb.get("response", {}).get("type") == "error", f"{label}: error response type")
            err = fb.get("response", {}).get("error", {})
            self.check(err.get("code") == expected_code, f"{label}: rejection code", {"expected": expected_code, "actual": err.get("code")})
            self.check(err.get("phase") == expected_phase, f"{label}: rejection phase", {"expected": expected_phase, "actual": err.get("phase")})
            self.check(first.get("output_sha256") == old_sha, f"{label}: old EXE bytes preserved on cache rejection")
            self.check(extra.get("rejection", {}).get("old_preserved") is True, f"{label}: rejection old_preserved flag")
            expected_hit = fault_type == "locked_artifact"
            if fault_type == "locked_artifact":
                self.check(extra.get("lock_released") is True, f"{label}: lock released")
            else:
                self.check(extra.get("corrupt_cache_entry_removed") is True, f"{label}: corrupt cache entry removed before recovery")
        recovery = case.get("recovery", {})
        rb = recovery.get("build", {})
        self.check(rb.get("exit") == 0 and rb.get("response", {}).get("exit_code") == 0, f"{label}: recovery exit 0")
        self.check_build_log(rb, f"{label} recovery")
        self.check(recovery.get("cache_hit") is expected_hit, f"{label}: recovery cache_hit expected", {"expected": expected_hit, "actual": recovery.get("cache_hit")})
        self.check(recovery.get("exe_sha256") == new_sha, f"{label}: recovery EXE matches expected new")
        self.check(recovery.get("identity_valid") is True and recovery.get("identity_sha256") == ident_sha, f"{label}: recovery identity valid")
        if recovery.get("identity_file"):
            self.validate_identity_bytes(recovery["identity_file"], ident_sha, materials, f"{label} recovery")
        rrun = recovery.get("run") or {}
        self.check(rrun.get("exit") == 0 and rrun.get("stdout_hex") == GOLDEN.hex() and rrun.get("stderr_hex") == "", f"{label}: recovery runs golden")
        if not expected_hit:
            repeat = case.get("recovery_repeat", {})
            repb = repeat.get("build") or {}
            self.check(repb.get("exit") == 0 and repb.get("response", {}).get("exit_code") == 0, f"{label}: repeat exit 0")
            self.check_build_log(repb, f"{label} repeat")
            self.check(repeat.get("cache_hit") is True, f"{label}: repeat cache_hit true")
            rrun2 = repeat.get("run") or {}
            self.check(rrun2.get("exit") == 0 and rrun2.get("stdout_hex") == GOLDEN.hex(), f"{label}: repeat runs golden")
        self.check(case.get("cache_final", {}).get("complete_valid") is True, f"{label}: final cache complete valid")

    def check_live(self, summary, old_sha, new_sha, ident_sha):
        if not self.work_root:
            return
        self.check(self.work_root.is_dir(), "live: work root exists")
        if not self.work_root.is_dir():
            return
        # Reference files.
        plain_out = self.work_root / "reference-plain" / "out.exe"
        ref_out = self.work_root / "reference-obf" / "out.exe"
        self.check(sha_file(plain_out) == old_sha, "live: reference plain EXE sha matches expected old")
        self.check(sha_file(ref_out) == new_sha, "live: reference obf EXE sha matches expected new")
        # Cache artifact of reference.
        cache_art = self.work_root / "reference-obf" / ".xiao-cache" / DOMAIN / summary["reference"]["expected_cache_key"] / "artifact"
        self.check(sha_file(cache_art) == new_sha, "live: reference cache artifact sha matches")
        for case in summary.get("cases", []):
            name = case["case"]
            snap = self.work_root / "snapshots" / f"{name}.exe"
            if case.get("kind") == "kill":
                expected = case["post_kill"]["output_sha256"]
                actual = sha_file(snap)
                self.check(actual == expected, f"live: {name} post-kill snapshot sha matches summary", {"expected": expected, "actual": actual})
                if self.can_run_live and snap.is_file():
                    try:
                        proc = subprocess.run([str(snap)], capture_output=True, timeout=30)
                        ok = proc.returncode == 0 and proc.stdout == GOLDEN and proc.stderr == b""
                        self.check(ok, f"live: {name} post-kill snapshot executes golden", {"exit": proc.returncode, "stdout_hex": proc.stdout.hex()})
                        self.live_checks.append({"case": name, "snapshot_sha256": actual, "run_exit": proc.returncode, "stdout_hex": proc.stdout.hex()})
                    except Exception as exc:
                        self.fail(f"live: {name} snapshot run failed: {exc}")
                # Re-check current recovery output.
                out = self.work_root / "cases" / name / "out.exe"
                self.check(sha_file(out) == new_sha, f"live: {name} recovered out.exe sha matches expected new")
                if self.can_run_live and out.is_file():
                    proc = subprocess.run([str(out)], capture_output=True, timeout=30)
                    self.check(proc.returncode == 0 and proc.stdout == GOLDEN and proc.stderr == b"", f"live: {name} recovered out.exe runs golden")
            elif case.get("kind") == "fault":
                out = self.work_root / "cases" / name / "out.exe"
                self.check(sha_file(out) == new_sha, f"live: {name} fault recovery out.exe sha matches expected new")
                if self.can_run_live and out.is_file():
                    proc = subprocess.run([str(out)], capture_output=True, timeout=30)
                    self.check(proc.returncode == 0 and proc.stdout == GOLDEN and proc.stderr == b"", f"live: {name} fault out.exe runs golden")
        if self.can_run_live and plain_out.is_file():
            proc = subprocess.run([str(plain_out)], capture_output=True, timeout=30)
            self.check(proc.returncode == 0 and proc.stdout == GOLDEN and proc.stderr == b"", "live: reference plain EXE runs golden")

    def check_files(self, summary):
        # Receipt file size and binary exclusion constraints.
        largest = 0
        for path in self.receipt.rglob("*"):
            if path.is_file():
                size = path.stat().st_size
                largest = max(largest, size)
                self.files_checked += 1
                if size >= 1024 * 1024:
                    self.fail(f"receipt file >=1MiB: {path.relative_to(self.receipt)} ({size})")
                if path.suffix.lower() in (".exe", ".dll", ".so", ".a", ".o"):
                    self.fail(f"binary artifact committed in receipt: {path.relative_to(self.receipt)}")
        self.check(largest < 1024 * 1024, "files: every receipt file <1MiB", {"largest": largest})

    def verify(self):
        summary_path = self.receipt / "summary.json"
        if not summary_path.is_file():
            self.fail("summary.json missing")
            return
        summary = read_json(summary_path)
        self.check(summary.get("platform") == self.platform, "summary platform matches")
        self.check("process" in summary.get("scope", "").lower() or "kill" in summary.get("scope", "").lower(), "summary scope states kill-based evidence")
        self.check("power-loss" in summary.get("scope", "").lower() or "not" in summary.get("scope", "").lower(), "summary scope disclaims power-loss proof")
        self.check(summary.get("complete") is True, "summary complete=true")
        self.check(summary.get("release_authorized") is False, "summary release_authorized=false")
        self.check(summary.get("r4_closed") is False, "summary r4_closed=false")
        not_run_text = json.dumps(summary.get("not_run", [])).lower()
        for term in ("power loss", "filesystem", "hardware", "r4"):
            self.check(term in not_run_text, f"not_run: explicitly excludes {term}")
        old_sha, new_sha, ident_sha, key = self.check_reference(summary)
        materials = summary.get("materials", {})
        for case in summary.get("cases", []):
            if case.get("kind") == "kill":
                self.check_kill_case(case, old_sha, new_sha, ident_sha, key, materials)
            elif case.get("kind") == "fault":
                self.check_fault_case(case, old_sha, new_sha, ident_sha, materials)
            else:
                self.fail(f"unknown case kind: {case.get('case')}")
        self.check_stats(summary)
        if self.work_root:
            self.check_live(summary, old_sha, new_sha, ident_sha)
        self.check_files(summary)
        self.summary_sha256 = sha_file(summary_path)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--receipt", required=True)
    parser.add_argument("--platform", choices=["windows", "linux"], required=True)
    parser.add_argument("--work-root", default=None)
    parser.add_argument("--repo", default=None)
    parser.add_argument("--out", default=None)
    parser.add_argument("--no-live-run", action="store_true")
    args = parser.parse_args()
    verifier = Verifier(args.receipt, args.platform, args.work_root, args.repo, run_live=not args.no_live_run)
    verifier.verify()
    report = {
        "verifier": "verify-txn-kill.py",
        "platform": args.platform,
        "receipt": str(P(args.receipt).resolve()),
        "work_root": str(P(args.work_root).resolve()) if args.work_root else None,
        "host_platform": verifier.host_platform,
        "live_work_checked": bool(args.work_root),
        "live_exec_checked": verifier.can_run_live,
        "passed": len(verifier.failures) == 0,
        "failures": verifier.failures,
        "checks_count": len(verifier.checks),
        "files_checked": verifier.files_checked,
        "materials_live": verifier.materials_live,
        "live_checks": verifier.live_checks,
        "summary_sha256": verifier.summary_sha256,
        "checks": verifier.checks,
        "release_authorized": False,
        "r4_closed": False,
    }
    text = json.dumps(report, indent=2, ensure_ascii=False) + "\n"
    if args.out:
        P(args.out).write_text(text, encoding="utf-8")
    print(json.dumps({k: report[k] for k in ("platform", "passed", "checks_count", "files_checked", "live_work_checked", "live_exec_checked", "failures")}, ensure_ascii=False))
    sys.exit(0 if report["passed"] else 1)


if __name__ == "__main__":
    main()
