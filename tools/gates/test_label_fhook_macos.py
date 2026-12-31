"""Local contract checks; these do not claim a macOS execution result."""
import ast
import json
from pathlib import Path
import unittest
import yaml

ROOT = Path(__file__).resolve().parents[2]


class WorkflowContract(unittest.TestCase):
    def test_workflow_scope(self):
        workflow = yaml.safe_load((ROOT / ".github/workflows/label-fhook-macos.yml").read_text(encoding="utf-8"))
        self.assertEqual(workflow.get("on", workflow.get(True)), {"workflow_dispatch": None})
        self.assertEqual(workflow["permissions"], {"contents": "read"})
        job = workflow["jobs"]["verify"]
        self.assertEqual(job["runs-on"], "macos-15")
        self.assertEqual(job["steps"][-1]["if"], "always()")
        self.assertEqual(job["steps"][0]["with"]["fetch-depth"], 0)

    def test_runner_contract(self):
        source = (ROOT / "tools/gates/label_fhook_macos.py").read_text(encoding="utf-8")
        manifest = ROOT / "docs/DevDocs/assets/25-label-fhook/entry-20261231/b1-baseline-gen35/manifest.json"
        manifest_record = json.loads(manifest.read_text(encoding="utf-8"))
        self.assertEqual(manifest_record["codegen_version"], 35)
        ast.parse(source)
        for value in ["91fb71a4", '"old-target"', '"current-target"', '"baseline-repeat"', '"not_run"', '"native_hooks_execution"', '"native_module_hooks"', '"native_inline_and_overflow"', '"native_call_transparency"', '"native_default_off_baseline"']:
            self.assertIn(value, source)
        self.assertIn('env.pop("XIAO_25_CAPTURE_NATIVE", None)', source)
        self.assertIn('"2"', source)
        for value in ['b1-baseline-gen35/macos', 'XIAO_25_MACOS_BASELINE_DIR', 'if baseline.is_dir()', 'missing frozen macOS generator 35 baseline']:
            self.assertIn(value, source)
        self.assertNotIn("abi126-capture", source)
        self.assertNotIn("capture_generator35_baseline", source)

    def test_no_platform_fallback(self):
        source = (ROOT / "core/rust/crates/xiao-driver/tests/label_fhook_baseline.rs").read_text(encoding="utf-8")
        for value in ['"windows" => root.join("windows")', '"linux" => root.join("posix")', '"macos" =>', 'XIAO_25_MACOS_BASELINE_DIR', 'root.join("macos")']:
            self.assertIn(value, source)
        self.assertIn("macOS ABI 1.26 baseline", source)


if __name__ == "__main__":
    unittest.main()
