"""Compare paired release replays against a Git revision on this machine."""

import argparse
import io
import json
import math
import os
import shutil
import subprocess
import tarfile
import tempfile
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[2]
PAIRS = 5
THRESHOLD_PCT = 15


def compare(base, current):
    if not base or not all(math.isfinite(x) and x > 0 for x in [*base, *current]):
        raise ValueError("Expected positive finite frame times")
    before, after = median(base), median(current)

    def slow(old, new):
        return new * 100 >= old * (100 + THRESHOLD_PCT)

    count = sum(slow(old, new) for old, new in zip(base, current, strict=True))
    return {
        "base_us": base,
        "current_us": current,
        "base_median_us": before,
        "current_median_us": after,
        "change_pct": 100 * (after - before) / before,
        "slow_pairs": count,
        "regressed": slow(before, after) and count > len(base) // 2,
    }


def verify(sample, expected_hash):
    if (sample["samples"], sample["framesPerRun"], sample["finishTicks"]) != (31, 240, 167):
        raise ValueError("Replay sample count, length or finish changed")
    if not sample["native"]["pixelHash"] == sample["wasm"]["pixelHash"] == expected_hash:
        raise ValueError("Native and Wasm pixels must match the preflight replay")


def release_env(environment):
    # Each snapshot owns its default target directory. Never reuse coverage builds.
    skip = {
        "RUSTC",
        "RUSTFLAGS",
        "CARGO_TARGET_DIR",
        "LLVM_PROFILE_FILE",
        "NODE_OPTIONS",
        "NODE_V8_COVERAGE",
    }
    env = {
        k: v
        for k, v in environment.items()
        if k not in skip and not k.startswith(("CARGO_PROFILE_", "CARGO_BUILD_"))
    }
    env.update(
        RUSTUP_TOOLCHAIN="stable",
        CARGO_ENCODED_RUSTFLAGS="-Cinstrument-coverage=no",
        RUSTC_WRAPPER="",
        RUSTC_WORKSPACE_WRAPPER="",
    )
    return env


def snapshots(commit, base, current):
    files = ("Cargo.toml", "Cargo.lock")
    dirs = ("crates", "clients")
    archive = subprocess.check_output(["git", "archive", commit], cwd=ROOT)
    with tarfile.open(fileobj=io.BytesIO(archive)) as source:
        for member in source:
            if member.isfile() and member.name.split("/")[0] in files + dirs:
                source.extract(member, base, filter="data")
    current.mkdir()
    for name in files:
        shutil.copyfile(ROOT / name, current / name)
    for name in dirs:
        shutil.copytree(ROOT / name, current / name, ignore=shutil.ignore_patterns("target"))

    # Use the same timing code on both revisions, including the native runner.
    for path in (base, current):
        (path / "web/public").mkdir(parents=True)
        for name in ("web/compare.mjs", "crates/game/examples/replay.rs"):
            shutil.copyfile(ROOT / name, path / name)


def prepare(path, env):
    target = "wasm32-unknown-unknown"
    build = ["cargo", "build", "--locked", "--quiet", "-p", "bellwake-web"]
    subprocess.run(
        [*build, "--target", target, "--profile", "wasm"],
        cwd=path,
        env=env,
        check=True,
    )
    shutil.copyfile(
        path / "target" / target / "wasm/bellwake_web.wasm", path / "web/public/bellwake.wasm"
    )
    run = ["cargo", "run", "--locked", "--quiet", "--release", "-p", "bellwake-game"]
    output = subprocess.check_output(
        [*run, "--example", "replay", "--", "1"],
        cwd=path,
        env=env,
    )
    return json.loads(output)


def measure(commit, env):
    with tempfile.TemporaryDirectory(prefix="bellwake-perf-") as tmp:
        paths = {"base": Path(tmp) / "base", "current": Path(tmp) / "current"}
        snapshots(commit, **paths)
        # Override shared output directories even when set in ~/.cargo/config.toml.
        environments = {}
        for key, path in paths.items():
            target = str(path / "target")
            environments[key] = dict(env, CARGO_TARGET_DIR=target, CARGO_BUILD_BUILD_DIR=target)
        preflight = {k: prepare(p, environments[k]) for k, p in paths.items()}
        if preflight["base"]["inputs"] != preflight["current"]["inputs"]:
            raise ValueError("Replay inputs differ between revisions")
        hashes = {k: run["pixelHash"] for k, run in preflight.items()}
        runs = {"base": [], "current": []}
        for pair in range(PAIRS):
            for key in paths if pair % 2 == 0 else reversed(paths):
                print(f"Release replay {pair + 1}/{PAIRS} {key}", flush=True)
                output = subprocess.check_output(
                    ["node", "web/compare.mjs"], cwd=paths[key], env=environments[key], timeout=120
                )
                sample = json.loads(output)
                verify(sample, hashes[key])
                runs[key].append(sample)
    results = {}
    for engine in ("native", "wasm"):
        timings = {k: [s[engine]["medianUs"] for s in samples] for k, samples in runs.items()}
        results[engine] = compare(**timings)
    return {"frame_hashes": hashes, "timings": results}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", default="HEAD", help="Git revision to compare against")
    args = parser.parse_args()
    env = release_env(os.environ)
    path = ROOT / "target/quality/performance.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    report = {"status": "error", "threshold_pct": THRESHOLD_PCT, "pairs": PAIRS}
    try:
        report["base"] = subprocess.check_output(
            ["git", "rev-parse", "--verify", "--end-of-options", f"{args.base}^{{commit}}"],
            cwd=ROOT,
            text=True,
        ).strip()
        for tool in ("rustc", "node"):
            report[tool] = subprocess.check_output([tool, "--version"], env=env, text=True).strip()
        report.update(measure(report["base"], env))
        failed = []
        for engine, data in report["timings"].items():
            print(
                f"{engine} {data['base_median_us']:.2f} -> {data['current_median_us']:.2f} µs/frame "
                f"({data['change_pct']:+.1f}%, {data['slow_pairs']}/{PAIRS} slow pairs)"
            )
            if data["regressed"]:
                failed.append(engine)
        report["status"] = "regressed" if failed else "passed"
        if failed:
            raise SystemExit(f"Performance regression in {', '.join(failed)}")
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        report["error"] = str(error)
        raise SystemExit(str(error)) from error
    finally:
        path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
