import io
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from contextlib import chdir, redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

if __package__:
    from . import compare
else:
    import compare


class Comparisons(unittest.TestCase):
    def test_only_controlled_mode_rejects_configuration_differences(self):
        with tempfile.TemporaryDirectory() as temp:
            repo = Path(temp)
            shutil.copy(compare.ROOT / "Cargo.toml", repo)
            for path in (
                "crates/game",
                "crates/desktop-core",
                "clients/desktop-raw",
                "clients/desktop-none",
            ):
                shutil.copytree(
                    compare.ROOT / path,
                    repo / path,
                    ignore=shutil.ignore_patterns("target", "__pycache__"),
                )
            with (repo / "clients/desktop-none/Cargo.toml").open("a") as manifest:
                manifest.write("\n[profile.release]\nopt-level = 2\n")
            output = repo / "report.json"
            with (
                chdir(repo),
                patch.object(compare, "ROOT", repo),
                redirect_stdout(io.StringIO()),
                redirect_stderr(io.StringIO()),
            ):
                for mode in ("independent", "controlled"):
                    args = [
                        "compare.py",
                        mode,
                        "--clients",
                        "none",
                        "--check",
                        "--output",
                        str(output),
                    ]
                    with patch.object(sys, "argv", args):
                        if mode == "independent":
                            compare.main()
                        else:
                            with self.assertRaisesRegex(SystemExit, "release settings differ"):
                                compare.main()
                    report = json.loads(output.read_text(encoding="utf-8"))
                    self.assertEqual(report["complete"], mode == "independent")
                    self.assertIn(
                        "release settings differ", report["clients"]["none"]["diff"]["blockers"]
                    )

    def test_cli_rejects_partial_replays_duplicate_clients_and_non_native_builds(self):
        for args, env in (
            (["--frames", "239"], {}),
            (["--clients", "raw", "raw"], {}),
            (["--debug"], {}),
            (["--clean", "--check"], {}),
            ([], {"CARGO_BUILD_TARGET": "foreign-host"}),
        ):
            with (
                self.subTest(args=args, env=env),
                chdir(compare.ROOT),
                patch.object(sys, "argv", ["compare.py", "controlled", *args]),
                patch.dict("os.environ", env),
                redirect_stderr(io.StringIO()),
                self.assertRaises(SystemExit) as error,
            ):
                compare.main()
            self.assertEqual(error.exception.code, 2)

    def test_replay_checks_output_and_panel_work_before_timing(self):
        sample = compare.parse_report(
            "verify ui=raw frames=240 finish_ticks=167 reset_ticks=0 pixel_hash=123 ui_updates=30",
            "verify",
            "raw",
        )
        compare.check_replay(sample, 123)
        compare.check_replay(dict(sample, ui="none", ui_updates=0), 123)
        for field in ("frames", "finish_ticks", "reset_ticks", "pixel_hash", "ui_updates"):
            with self.subTest(field=field), self.assertRaises(ValueError):
                compare.check_replay(dict(sample, **{field: 999}), 123)
        with self.assertRaises(ValueError):
            compare.parse_report("verify ui=gpui frames=240", "verify", "egui")
        with self.assertRaisesRegex(ValueError, "expected one verify"):
            compare.parse_report("verify ui=raw\nverify ui=raw", "verify", "raw")

    def test_dependency_only_cli_uses_standalone_graphs(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / "compare.json"
            cli = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "benchmarks.compare",
                    "controlled",
                    "--check",
                    "--clients",
                    "none",
                    "raw",
                    "egui",
                    "slint",
                    "--output",
                    output,
                ],
                cwd=compare.ROOT,
                check=True,
                capture_output=True,
            )
            results = json.loads(output.read_text(encoding="utf-8"))["clients"]
            self.assertEqual(set(results), {"none", "raw", "egui", "slint"})
            for ui, report in results.items():
                packages = {key.split("@")[0] for key in report["packages"]}
                self.assertGreater(report["locked_external"], report["total"])
                self.assertTrue(set(report["inactive"]).isdisjoint(report["packages"]))
                self.assertEqual("font8x8" in packages, ui == "raw")
                self.assertEqual("egui" in packages, ui == "egui")
                self.assertEqual("slint" in packages, ui == "slint")
                self.assertFalse({"gpui", "iced_widget"} & packages)
                for key in report["inactive"]:
                    if key.startswith(("wgpu@", "winit@")):
                        self.assertIn(f"{key} is locked but inactive".encode(), cli.stdout)
                self.assertEqual(report["diff"]["blockers"], [])
