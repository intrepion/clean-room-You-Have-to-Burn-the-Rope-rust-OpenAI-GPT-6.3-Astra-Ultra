import unittest

if __package__:
    from . import performance
else:
    import performance


class ReleaseComparison(unittest.TestCase):
    def test_sustained_slowdown_fails_but_outliers_and_inconsistent_pairs_pass(self):
        base = [100] * 5
        self.assertTrue(performance.compare(base, [120, 115, 130, 104, 100])["regressed"])
        self.assertFalse(performance.compare(base, [113, 112, 100, 102, 500])["regressed"])
        # A jump in the median alone can come from shifting background load.
        result = performance.compare([100, 100, 100, 200, 200], [120, 120, 105, 205, 205])
        self.assertEqual(result["change_pct"], 20)
        self.assertFalse(result["regressed"])

    def test_invalid_timings_cannot_produce_a_passing_report(self):
        for value in [0, -1, float("nan"), float("inf")]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                performance.compare([100], [value])

    def test_native_and_wasm_must_render_the_same_completed_run(self):
        sample = {
            "samples": 31,
            "framesPerRun": 240,
            "finishTicks": 167,
            "native": {"pixelHash": 123},
            "wasm": {"pixelHash": 123},
        }
        performance.verify(sample, 123)
        for field, value in [
            ("framesPerRun", 120),
            ("finishTicks", 0),
            ("samples", 1),
            ("native", {"pixelHash": 12}),
            ("wasm", {"pixelHash": 10}),
        ]:
            with self.subTest(field=field), self.assertRaises(ValueError):
                performance.verify({**sample, field: value}, 123)

    def test_release_builds_discard_coverage_and_profile_overrides(self):
        env = performance.release_env(
            {
                "PATH": "tools",
                "RUSTFLAGS": "-C instrument-coverage",
                "CARGO_ENCODED_RUSTFLAGS": "-Cinstrument-coverage",
                "CARGO_PROFILE_RELEASE_OPT_LEVEL": "0",
                "RUSTC_WRAPPER": "instrument.sh",
                "LLVM_PROFILE_FILE": "test.profraw",
                "NODE_V8_COVERAGE": "results",
            }
        )
        self.assertEqual(env["PATH"], "tools")
        self.assertEqual(env["RUSTUP_TOOLCHAIN"], "stable")
        self.assertEqual(env["CARGO_ENCODED_RUSTFLAGS"], "-Cinstrument-coverage=no")
        self.assertFalse(env.get("RUSTC_WRAPPER"))
        for key in (
            "RUSTFLAGS",
            "LLVM_PROFILE_FILE",
            "NODE_V8_COVERAGE",
            "CARGO_PROFILE_RELEASE_OPT_LEVEL",
        ):
            self.assertNotIn(key, env)
