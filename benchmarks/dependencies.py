"""Inspect the active Cargo graph for each locked desktop build."""

import json
import subprocess
import tomllib
from collections import Counter, defaultdict
from pathlib import Path

GRAPHICS = ("wgpu", "winit", "wgpu-core", "wgpu-hal", "wgpu-types", "naga")
SHARED = ("bellwake-game", "bellwake-desktop-core")


def _versions(packages):
    versions = defaultdict(list)
    for key in sorted(packages):
        name, version = key.split("@")
        versions[name].append(version)
    return versions


def inspect_dependencies(manifest: Path, target: str) -> dict:
    """Count each external name/version once, including build dependencies."""

    def cargo(command, *args):
        return subprocess.check_output(
            ["cargo", command, "--locked", "--manifest-path", manifest, *args],
            text=True,
            encoding="utf-8",
        )

    # Metadata includes packages outside the normal + build graph. Use it
    # for licenses and paths only. Tree reflects the selected build features.
    metadata = json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", target))
    by_id = {}
    for package in metadata["packages"]:
        key = f"{package['name']}@{package['version']}"
        if key in by_id:
            raise ValueError(f"{manifest}: ambiguous sources for {key}")
        by_id[key] = package

    tree = cargo(
        "tree",
        "--target",
        target,
        "--edges",
        "normal,build",
        "--prefix",
        "depth",
        "--format",
        "|{p}|{f}",
    )
    features = defaultdict(set)
    direct = set()
    shared = {}
    for line in tree.splitlines():
        depth, package, flags = line.removesuffix(" (*)").split("|", 2)
        name, version = package.split()[:2]
        key = f"{name}@{version.removeprefix('v')}"
        info = by_id[key]
        if info["source"] is None and name not in GRAPHICS:
            if name in SHARED:
                shared[name] = str(Path(info["manifest_path"]).resolve())
            continue
        if depth == "1":
            direct.add(key)
        # The build and target instances of a crate can use different features.
        features[key].update(filter(None, flags.split(",")))

    packages = {
        key: {
            "features": sorted(flags),
            "direct": key in direct,
            "license": by_id[key]["license"],
            "source": by_id[key]["source"] or by_id[key]["manifest_path"],
        }
        for key, flags in sorted(features.items())
    }
    versions = _versions(packages)
    with manifest.with_suffix(".lock").open("rb") as lock:
        locked = {
            f"{p['name']}@{p['version']}" for p in tomllib.load(lock)["package"] if "source" in p
        }
    return {
        "total": len(packages),
        "locked_external": len(locked),
        "inactive": sorted(locked - packages.keys()),
        "direct": len(direct),
        "transitive": len(packages) - len(direct),
        "packages": packages,
        "duplicates": {k: v for k, v in versions.items() if len(v) > 1},
        "licenses": dict(Counter(p["license"] for p in packages.values() if p["license"])),
        "missing_licenses": [k for k, p in packages.items() if not p["license"]],
        "graphics": {
            name: {v: packages[f"{name}@{v}"]["features"] for v in versions[name]}
            for name in GRAPHICS
        },
        "shared": shared,
    }


def _drift(before, after):
    return {
        key: {"reference": before[key], "candidate": after[key]}
        for key in sorted(before.keys() & after.keys())
        if before[key] != after[key]
    }


def compare_dependencies(reference: dict, candidate: dict) -> dict:
    """Separate general dependency drift from changes to the common renderer."""
    old, new = reference["packages"], candidate["packages"]
    sources = _drift(
        {k: p.get("source") for k, p in old.items()},
        {k: p.get("source") for k, p in new.items()},
    )
    blockers = []
    for name in GRAPHICS:
        before = reference["graphics"].get(name, {})
        after = candidate["graphics"].get(name, {})
        if name not in ("wgpu", "winit") and not before and not after:
            continue
        if len(before) != 1 or len(after) != 1:
            blockers.append(f"expected one active {name} version per client")
        elif before != after:
            blockers.append(f"{name} versions or features differ")
        elif any(f"{name}@{v}" in sources for v in before):
            blockers.append(f"{name} sources differ")
    for name in SHARED:
        path = reference["shared"].get(name)
        if not path or path != candidate["shared"].get(name):
            blockers.append(f"missing or different local {name} path")

    return {
        "added": sorted(new.keys() - old.keys()),
        "removed": sorted(old.keys() - new.keys()),
        "version_drift": _drift(_versions(old), _versions(new)),
        "source_drift": sources,
        "feature_drift": _drift(
            {k: p["features"] for k, p in old.items()},
            {k: p["features"] for k, p in new.items()},
        ),
        "blockers": blockers,
    }
