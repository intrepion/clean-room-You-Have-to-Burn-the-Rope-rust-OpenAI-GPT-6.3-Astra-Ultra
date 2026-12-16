import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class CoverageGate(unittest.TestCase):
    def compare(self, old, new):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp) / "base.json"
            head = Path(tmp) / "head.json"
            base.write_text(json.dumps(old))
            head.write_text(json.dumps(new))
            return subprocess.run(
                [sys.executable, Path(__file__).with_name("report.py"), head, "--base", base],
                text=True,
                capture_output=True,
                check=False,
            )

    def test_an_improvement_does_not_hide_a_smaller_drop_in_another_component(self):
        old = {
            "one": {"lines": [1, 2], "branches": [0, 0]},
            "two": {"lines": [2, 2], "branches": [99999, 100000]},
        }
        new = {
            "one": {"lines": [2, 2], "branches": [0, 0]},
            "two": {"lines": [3, 3], "branches": [99998, 100000]},
        }
        result = self.compare(old, new)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("two branches", result.stderr)
        self.assertEqual(self.compare(new, new).returncode, 0)

    def test_removed_metrics_and_missing_reports_cannot_pass(self):
        covered = {"core": {"lines": [1, 2], "branches": [1, 1]}}
        for missing in (None, [0, 0], [2, 1]):
            with self.subTest(missing=missing):
                now = {"core": {"lines": [1, 2], "branches": missing}}
                self.assertNotEqual(self.compare(covered, now).returncode, 0)
        self.assertNotEqual(self.compare(covered, {}).returncode, 0)
        self.assertNotEqual(self.compare(covered, {"other": covered["core"]}).returncode, 0)

    def test_unavailable_branches_are_distinct_from_no_sites(self):
        sample = {
            "swift": {"lines": [1, 1], "branches": None, "regions": [2, 3]},
            "jni": {"lines": [1, 1], "branches": [0, 0]},
        }
        result = self.compare(sample, sample)
        self.assertEqual(result.returncode, 0)
        self.assertIn("Unavailable", result.stdout)
        self.assertIn("No sites", result.stdout)
        self.assertIn("2/3", result.stdout)

    def test_initial_floors_apply_before_the_first_base_revision_exists(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "web.json"
            path.write_text(json.dumps({"web/play.ts": {"lines": [99, 100], "branches": [1, 1]}}))
            result = subprocess.run(
                [sys.executable, Path(__file__).with_name("report.py"), path, "--minimum", "web"],
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("web/play.ts lines", result.stderr)
            self.assertIn("web/discovery.ts missing", result.stderr)
