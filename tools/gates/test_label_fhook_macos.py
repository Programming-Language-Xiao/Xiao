"""Local contract checks; these do not claim a macOS execution result."""
import ast
import json
from pathlib import Path
import unittest
import yaml

ROOT = Path(__file__).resolve().parents[2]
NATIVE_BASELINE = "docs/DevDocs/assets/25-label-fhook/entry-20261231/native-baseline-abi126-gen35"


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
        for value in ['"current-target"', '"baseline-repeat"', '"not_run"', '"native_hooks_execution"', '"native_module_hooks"', '"native_inline_and_overflow"', '"native_call_transparency"', '"native_default_off_baseline"']:
            self.assertIn(value, source)
        self.assertIn('env.pop("XIAO_25_CAPTURE_NATIVE", None)', source)
        self.assertIn('"2"', source)
        for value in ['b1-baseline-gen35/macos', 'XIAO_25_MACOS_BASELINE_DIR', 'if baseline.is_dir()', 'missing frozen macOS generator 35 baseline']:
            self.assertIn(value, source)

    def test_native_baseline_contract(self):
        runner = (ROOT / "tools/gates/label_fhook_macos.py").read_text(encoding="utf-8")
        manifest = json.loads((ROOT / NATIVE_BASELINE / "manifest.json").read_text(encoding="utf-8"))
        revision = manifest["baseline"]
        self.assertTrue(revision.startswith("7cf6c12f"))
        self.assertIn(f'ABI126_NATIVE_BASELINE_REVISION = "{revision[:8]}"', runner)
        self.assertIn(f'ABI126_NATIVE_BASELINE = "{NATIVE_BASELINE}"', runner)
        self.assertTrue((ROOT / NATIVE_BASELINE / "capture.rs").is_file())
        ast.parse(runner)
        for value in [
            'ABI126_NATIVE_BASELINE_REVISION,',
            'f"{ABI126_NATIVE_BASELINE}/capture.rs"',
            '"abi126-native-target"',
            '"abi126-native-runtime"',
            '"abi126-native-capture"',
            '"capture_native_abi126"',
            '"XIAO_25_NATIVE_CAPTURE_DIR": str(native)',
            '"XIAO_25_MACOS_NATIVE_BASELINE_DIR"',
            'extra=fixed_runtime',
        ]:
            self.assertIn(value, runner)
        self.assertNotIn("capture_old_native", runner)

        native_test = (ROOT / "core/rust/crates/xiao-driver/tests/label_fhook_native.rs").read_text(encoding="utf-8")
        for value in [NATIVE_BASELINE, '"windows" =>', '"linux" =>', '"macos" =>', '"XIAO_25_MACOS_NATIVE_BASELINE_DIR"', revision[:8]]:
            self.assertIn(value, native_test)
        for capture_var in ["XIAO_25_CAPTURE_NATIVE", "XIAO_25_NATIVE_CAPTURE_DIR"]:
            self.assertNotIn(capture_var, native_test)
        self.assertNotIn("entry-20261216", native_test)

    def test_no_platform_fallback(self):
        source = (ROOT / "core/rust/crates/xiao-driver/tests/label_fhook_baseline.rs").read_text(encoding="utf-8")
        for value in ['"windows" => root.join("windows")', '"linux" => root.join("posix")', '"macos" =>', 'XIAO_25_MACOS_BASELINE_DIR', 'root.join("macos")']:
            self.assertIn(value, source)
        self.assertIn("macOS ABI 1.26 baseline", source)


if __name__ == "__main__":
    unittest.main()
