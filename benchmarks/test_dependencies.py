import json
import unittest
from copy import deepcopy
from pathlib import Path
from unittest.mock import patch

if __package__:
    from .dependencies import compare_dependencies, inspect_dependencies
else:
    from dependencies import compare_dependencies, inspect_dependencies


class DependencyComparison(unittest.TestCase):
    def setUp(self):
        self.raw = {
            "shared": {
                "bellwake-game": "/game/Cargo.toml",
                "bellwake-desktop-core": "/desktop-core/Cargo.toml",
            },
            "graphics": {"wgpu": {"31.0.1": ["vulkan"]}, "winit": {"0.30.13": []}},
            "packages": {
                "serde@1.0.0": {"features": ["std"]},
                "syn@2.0.1": {"features": []},
            },
        }
        self.ui = deepcopy(self.raw)

    def test_framework_dependencies_are_reported_without_blocking(self):
        packages = self.ui["packages"]
        packages["egui@0.37.0"] = {"features": []}
        packages["serde@1.0.0"]["features"].append("derive")
        packages["syn@2.0.2"] = packages.pop("syn@2.0.1")
        diff = compare_dependencies(self.raw, self.ui)
        self.assertEqual(diff["added"], ["egui@0.37.0", "syn@2.0.2"])
        self.assertEqual(diff["removed"], ["syn@2.0.1"])
        self.assertEqual(diff["version_drift"]["syn"]["candidate"], ["2.0.2"])
        self.assertEqual(diff["feature_drift"]["serde@1.0.0"]["reference"], ["std"])
        self.assertEqual(diff["blockers"], [])

    def test_renderer_version_feature_or_duplicate_blocks_controlled_comparison(self):
        for name, versions in [
            ("wgpu", {"30.0.2": ["vulkan"]}),
            ("wgpu", {"31.0.1": ["vulkan"], "30.0.2": []}),
            ("wgpu", {"31.0.1": ["vulkan", "gles"]}),
            ("winit", {"0.30.13": ["x11"]}),
            ("winit", {}),
        ]:
            with self.subTest(name=name, versions=versions):
                ui = deepcopy(self.raw)
                ui["graphics"][name] = versions
                self.assertTrue(compare_dependencies(self.raw, ui)["blockers"])

    def test_both_clients_must_use_the_same_local_shared_crates(self):
        self.ui["shared"]["bellwake-game"] = "/copy/game/Cargo.toml"
        self.assertTrue(compare_dependencies(self.raw, self.ui)["blockers"])
        del self.raw["shared"]["bellwake-desktop-core"]
        self.assertTrue(compare_dependencies(self.raw, self.raw)["blockers"])

    def test_renderer_internals_and_package_sources_must_match(self):
        self.ui["graphics"]["wgpu-core"] = {"31.0.2": ["vulkan"]}
        self.assertTrue(compare_dependencies(self.raw, self.ui)["blockers"])
        self.ui = deepcopy(self.raw)
        self.raw["packages"]["wgpu@31.0.1"] = {"features": [], "source": "registry"}
        self.ui["packages"]["wgpu@31.0.1"] = {"features": [], "source": "git"}
        self.assertTrue(compare_dependencies(self.raw, self.ui)["blockers"])

    def test_same_name_and_version_from_two_sources_cannot_share_a_count(self):
        packages = [
            {"name": "toolkit", "version": "1.0", "source": source}
            for source in ("git", "registry")
        ]
        with (
            patch("subprocess.check_output", return_value=json.dumps({"packages": packages})),
            self.assertRaisesRegex(ValueError, "ambiguous sources for toolkit@1.0"),
        ):
            inspect_dependencies(Path("Cargo.toml"), "host")
