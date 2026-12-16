"""Exercise the CLI with real Cargo workspaces and deterministic, display-free clients."""

import io
import json
import os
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


# These programs implement the benchmark wire protocol. Their output is intentionally
# synthetic so tests can check medians, run order and mismatched work across machines.
CLIENT = r"""
use std::{env, fs};

fn main() {
    let ui = env!("CARGO_PKG_NAME").strip_prefix("bellwake-desktop-").unwrap();
    let mut updates = if ui == "raw" { 30 } else { 0 };
    let fault = env::var("BELLWAKE_TEST_FAULT").unwrap_or_default();
    if env::args().nth(1).unwrap() == "--verify-replay" {
        let hash = if ui == "raw" && fault == "pixels" { 111 } else { 123 };
        println!("verify ui={ui} frames=240 finish_ticks=167 reset_ticks=0 pixel_hash={hash} ui_updates={updates}");
        return;
    }
    let mut log = fs::read_to_string("passes").unwrap_or_default();
    let p50 = [3.5, 9.5, 1.5][log.matches(ui).count()];
    log.push_str(&format!("{ui}\n"));
    fs::write("passes", log).unwrap();
    let frames = env::args().nth(2).unwrap();
    if ui == "raw" && fault == "work" { updates = 0; }
    let gpu = if ui == "raw" && fault == "display" { "B" } else { "A" };
    let rss = if ui == "raw" { "2048" } else { "unavailable" };
    println!("wgpu ui={ui} frames={frames} gpu={gpu} surface=960x540 ui_updates={updates} \
        p50_ms={p50} p95_ms=10.4 cpu_ms_per_frame=0.2 mean_ui_paint_us=11.5 startup_ms=25 peak_rss_kib={rss}");
}
"""


class Pipeline(unittest.TestCase):
    def setUp(self):
        self.repo = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.enterContext(chdir(self.repo))
        self.enterContext(patch.object(compare, "ROOT", self.repo))
        self.enterContext(
            patch.dict(
                os.environ,
                CARGO_HOME=str(self.repo / "cargo"),
                BELLWAKE_TEST_FAULT="",
                CARGO_TARGET_DIR=str(self.repo / "target"),
            )
        )
        self.enterContext(redirect_stdout(io.StringIO()))
        self.enterContext(redirect_stderr(io.StringIO()))
        self.output = self.repo / "result.json"
        for ui in ("none", "raw"):
            path = self.repo / "clients" / f"desktop-{ui}"
            (path / "src").mkdir(parents=True)
            (path / "Cargo.toml").write_text(
                f'[workspace]\n[package]\nname="bellwake-desktop-{ui}"\nversion="1.0.0"\nedition="2024"\n'
            )
            (path / "src/main.rs").write_text(CLIENT)
            subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=path, check=True)

    def cli(self, *args):
        argv = [
            "compare.py",
            "independent",
            "--clients",
            "none",
            "raw",
            "--frames",
            "240",
            "--output",
            str(self.output),
            *args,
        ]
        with patch.object(sys, "argv", argv):
            compare.main()
        return json.loads(self.output.read_text())

    def test_clean_build_records_median_in_rotating_order_and_missing_rss(self):
        report = self.cli("--clean")
        self.assertTrue(report["complete"])
        self.assertEqual(
            (self.repo / "passes").read_text().split(),
            ["none", "raw", "raw", "none", "none", "raw"],
        )
        self.assertIsNone(report["clients"]["none"]["median"]["peak_rss_kib"])
        raw = report["clients"]["raw"]
        self.assertEqual(raw["median"]["peak_rss_kib"], 2048)
        self.assertEqual(raw["median"]["p50_ms"], 3.5)
        for key in ("clean_build_s", "binary_rebuild_s", "binary_bytes"):
            self.assertGreater(raw[key], 0)

    def test_debug_verification_never_times_frames(self):
        report = self.cli("--verify-only", "--debug")
        self.assertEqual(report["profile"], "dev")
        self.assertEqual(report["clients"]["raw"]["replay"]["pixel_hash"], 123)
        self.assertFalse((self.repo / "passes").exists())

    def test_changed_inputs_or_display_invalidate_the_report(self):
        for fault, reason in (
            ("pixels", "pixel_hash"),
            ("work", "different timed workload"),
            ("display", "GPU or surface changed"),
        ):
            with self.subTest(fault=fault), patch.dict(os.environ, BELLWAKE_TEST_FAULT=fault):
                with self.assertRaisesRegex(SystemExit, reason):
                    self.cli()
                report = json.loads(self.output.read_text())
                self.assertFalse(report["complete"])
                self.assertIn(reason, report["error"])
                if fault == "pixels":
                    self.assertFalse((self.repo / "passes").exists())

    def test_audit_reports_findings_but_propagates_scanner_failures(self):
        run = subprocess.run
        finding = {"package": {"name": "sample", "version": "1.1"}, "advisory": {"id": "TEST-1"}}
        results = {"database": {}, "vulnerabilities": {"list": [finding]}, "warnings": {}}

        def scanner(args, **kwargs):
            if args[:2] == ["cargo", "audit"]:
                return subprocess.CompletedProcess(args, 1, stdout=json.dumps(results))
            return run(args, **kwargs)

        with patch.object(subprocess, "run", scanner):
            report = self.cli("--check", "--audit")
            self.assertEqual(
                report["clients"]["raw"]["audit"]["vulnerabilities"],
                [{"package": "sample@1.1", "id": "TEST-1"}],
            )
            results["vulnerabilities"]["list"] = []
            with self.assertRaisesRegex(SystemExit, "non-zero exit"):
                self.cli("--check", "--audit")

    def test_clean_build_rejects_wrong_target_and_cached_artifacts(self):
        read = subprocess.check_output

        def cargo(args, **kwargs):
            if args[:2] == ["cargo", "build"]:
                target = Path(args[args.index("--target-dir") + 1])
                name = args[args.index("--bin") + 1]
                artifact = (self.repo if foreign else target) / "release" / name
                return json.dumps(
                    {
                        "reason": "compiler-artifact",
                        "executable": str(artifact),
                        "target": {"name": name},
                        "fresh": not foreign,
                    }
                ).encode()
            return read(args, **kwargs)

        with patch.object(subprocess, "check_output", cargo):
            for foreign, message in (
                (True, "unexpected build target"),
                (False, "reused artifacts"),
            ):
                with self.subTest(foreign=foreign), self.assertRaisesRegex(SystemExit, message):
                    self.cli("--clean")
