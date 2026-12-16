import json
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class Workspaces(unittest.TestCase):
    def test_each_client_is_a_standalone_workspace(self):
        for mode in ("none", "raw", "egui", "gpui", "iced", "slint"):
            with self.subTest(mode=mode):
                path = ROOT / "clients" / f"desktop-{mode}"
                self.assertTrue((path / "Cargo.lock").is_file())
                data = json.loads(
                    subprocess.check_output(
                        [
                            "cargo",
                            "metadata",
                            "--format-version",
                            "1",
                            "--no-deps",
                            "--locked",
                            "--manifest-path",
                            path / "Cargo.toml",
                        ]
                    )
                )
                self.assertEqual(Path(data["workspace_root"]).resolve(), path)
                self.assertEqual(len(data["workspace_members"]), 1)
