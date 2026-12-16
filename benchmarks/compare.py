"""Compare Bellwake desktop executables built from separate Cargo workspaces."""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
from pathlib import Path
from statistics import median

if __package__:
    from .dependencies import compare_dependencies, inspect_dependencies
else:
    from dependencies import compare_dependencies, inspect_dependencies

ROOT = Path(__file__).resolve().parents[1]
CLIENTS = ("none", "raw", "gpui", "egui", "slint", "iced")
METRICS = ("p50_ms", "p95_ms", "cpu_ms_per_frame", "mean_ui_paint_us", "startup_ms", "peak_rss_kib")


def manifest(ui):
    return ROOT / "clients" / f"desktop-{ui}" / "Cargo.toml"


def audit(lock, refresh):
    args = ["cargo", "audit", "--file", lock, "--json"]
    if not refresh:
        args.append("--no-fetch")
    # cargo-audit exits nonzero on findings. Preserve them in the report.
    run = subprocess.run(args, check=False, stdout=subprocess.PIPE)
    result = json.loads(run.stdout)
    findings = result["vulnerabilities"]["list"]
    if run.returncode and not findings:
        run.check_returncode()

    def describe(item):
        pkg = item["package"]
        return {
            "package": f"{pkg['name']}@{pkg['version']}",
            "id": (item.get("advisory") or {}).get("id"),
        }

    return {
        "database": result["database"],
        "vulnerabilities": list(map(describe, findings)),
        "warnings": {k: list(map(describe, v)) for k, v in result["warnings"].items()},
    }


def inspect(ui, host, profile):
    path = manifest(ui)
    settings = tomllib.loads(path.read_text(encoding="utf-8"))
    return {
        "manifest": str(path.relative_to(ROOT)),
        "profile": settings.get("profile", {}).get(profile, {}),
        **inspect_dependencies(path, host),
    }


def inventory(args, report):
    host, profile = report["host"], report["profile"]
    reference = inspect("raw", host, profile)
    report["raw_reference"] = {k: reference[k] for k in ("graphics", "shared", "profile")}
    differences = []
    print("UI     active locked  added removed versions  features  duplicates  wgpu / winit")
    for index, ui in enumerate(args.clients):
        item = reference if ui == "raw" else inspect(ui, host, profile)
        report["clients"][ui] = item
        diff = item["diff"] = compare_dependencies(reference, item)
        if item["profile"] != reference["profile"]:
            diff["blockers"].append(f"{profile} settings differ")
        graphics = " / ".join(",".join(item["graphics"][k]) for k in ("wgpu", "winit"))
        print(
            f"{ui:6} {item['total']:6} {item['locked_external']:6} {len(diff['added']):6} {len(diff['removed']):6}"
            f" {len(diff['version_drift']):9} {len(diff['feature_drift']):9}"
            f" {len(item['duplicates']):11}  {graphics}",
            flush=True,
        )
        for key in item["inactive"]:
            if key.startswith(("wgpu@", "winit@")):
                print(f"  {key} is locked but inactive on this target")
        if args.audit:
            result = item["audit"] = audit(manifest(ui).with_suffix(".lock"), index == 0)
            print(
                f"  Lockfile vulnerabilities: {len(result['vulnerabilities'])}, "
                f"warnings: {sum(map(len, result['warnings'].values()))}"
            )
        for reason in diff["blockers"]:
            differences.append(f"{ui}: {reason}")
            print(f"  {reason}", file=sys.stderr)
    if differences and args.mode == "controlled":
        raise ValueError("Controlled comparison stopped. " + ", ".join(differences))


def build(ui, item, args, temp):
    name = f"bellwake-desktop-{ui}"
    print(f"Building {name} from {item['manifest']}", flush=True)
    target = Path(temp) / ui if args.clean else args.target_dir
    env = os.environ.copy()
    flags = [
        "--locked",
        "--manifest-path",
        manifest(ui),
        "--bin",
        name,
        "--target-dir",
        target,
        "--message-format=json-render-diagnostics",
        "--quiet",
    ]
    if not args.debug:
        flags.append("--release")
    if args.clean:
        env.update(CARGO_BUILD_BUILD_DIR=str(target), RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="")
        # Prime downloads before starting the clock. Leave the user's build cache alone.
        subprocess.run(
            ["cargo", "fetch", "--locked", "--manifest-path", manifest(ui), "--target", args.host],
            check=True,
        )
        flags.append("--offline")
    start = time.perf_counter()
    output = subprocess.check_output(["cargo", "build", *flags], env=env)
    elapsed = time.perf_counter() - start
    artifacts = [
        obj for obj in map(json.loads, output.splitlines()) if obj["reason"] == "compiler-artifact"
    ]
    (binary,) = (
        Path(obj["executable"])
        for obj in artifacts
        if obj["executable"] and obj["target"]["name"] == name
    )
    if binary.parents[1].resolve() not in (target, target / args.host):
        raise ValueError("unexpected build target, check Cargo build.target configuration")
    if args.clean:
        if any(obj["fresh"] for obj in artifacts):
            raise ValueError(f"{ui}: Cargo reused artifacts during a clean build")
        item["clean_build_s"] = elapsed
        # cargo rustc replaces the final executable. Measure the original release build.
        binary = Path(shutil.copy2(binary, temp))
        # Change a rustc option for the leaf binary only. Keep its dependencies warm.
        start = time.perf_counter()
        subprocess.run(
            ["cargo", "rustc", *flags, "--", "--cfg", "bellwake_rebuild"],
            env=env,
            stdout=subprocess.DEVNULL,
            check=True,
        )
        item["binary_rebuild_s"] = time.perf_counter() - start
        shutil.rmtree(target)
        print(f"{ui}: clean {elapsed:.2f}s, binary rebuild {item['binary_rebuild_s']:.2f}s")
    item["binary_bytes"] = binary.stat().st_size
    return binary


def parse_report(text, prefix, ui):
    lines = [line for line in text.splitlines() if line.startswith(prefix + " ")]
    if len(lines) != 1:
        raise ValueError(f"{ui}: expected one {prefix} report, received {text!r}")
    values = {}
    for field in lines[0].split()[1:]:
        key, value = field.split("=", 1)
        if key in ("gpu", "surface", "ui"):
            values[key] = value
        elif key == "peak_rss_kib" and value == "unavailable":
            values[key] = None
        else:
            values[key] = float(value) if "." in value else int(value)
    if values["ui"] != ui:
        raise ValueError(f"{ui}: executable selected {values['ui']}")
    return values


def check_replay(sample, expected_hash):
    expected = {
        "frames": 240,
        "finish_ticks": 167,
        "reset_ticks": 0,
        "ui_updates": 0 if sample["ui"] == "none" else 30,
        "pixel_hash": expected_hash,
    }
    for field, value in expected.items():
        if sample[field] != value:
            raise ValueError(f"{sample['ui']}: replay mismatch for {field}")


def verify(binaries, clients):
    expected_hash = None
    for ui, binary in binaries.items():
        text = subprocess.check_output([binary, "--verify-replay"], text=True, timeout=120)
        result = clients[ui]["replay"] = parse_report(text, "verify", ui)
        if expected_hash is None:
            expected_hash = result["pixel_hash"]
        check_replay(result, expected_hash)
        print(
            f"{ui:6} {clients[ui]['binary_bytes'] / 2**20:6.2f} MiB  "
            f"hash {expected_hash}  {result['ui_updates']} panel updates",
            flush=True,
        )


def measure(args, binaries, clients):
    display = None
    for i in range(args.runs):
        offset = i % len(args.clients)
        order = args.clients[offset:] + args.clients[:offset]
        print(f"Pass {i + 1}: {' '.join(order)}", flush=True)
        for ui in order:
            text = subprocess.check_output(
                [binaries[ui], "--bench", str(args.frames)], text=True, timeout=60 + args.frames
            )
            sample = parse_report(text, "wgpu", ui)
            if sample["frames"] != args.frames or sample["ui_updates"] != (
                clients[ui]["replay"]["ui_updates"] * (args.frames // 240)
            ):
                raise ValueError(f"{ui}: different timed workload")
            current = (sample["gpu"], sample["surface"])
            if display and current != display:
                raise ValueError(f"{ui}: GPU or surface changed from {display} to {current}")
            display = current
            clients[ui].setdefault("samples", []).append(sample)
    print("UI     p50 ms   p95 ms   CPU ms/frame  paint us   start ms    RSS KiB")
    for ui, item in clients.items():
        summary = item["median"] = {}
        for metric in METRICS:
            values = [sample[metric] for sample in item["samples"]]
            summary[metric] = None if None in values else median(values)
        rss = summary["peak_rss_kib"]
        print(
            f"{ui:6} {summary['p50_ms']:6.3f} {summary['p95_ms']:8.3f}"
            f" {summary['cpu_ms_per_frame']:14.3f} {summary['mean_ui_paint_us']:9.2f}"
            f" {summary['startup_ms']:10.2f} {rss if rss is not None else 'n/a':>10}"
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("controlled", "independent"))
    parser.add_argument("--clients", choices=CLIENTS, nargs="+", default=CLIENTS)
    steps = parser.add_mutually_exclusive_group()
    steps.add_argument("--check", action="store_true", help="inspect locked dependencies only")
    steps.add_argument(
        "--verify-only", action="store_true", help="build and replay without a display"
    )
    parser.add_argument("--debug", action="store_true", help="use dev profile for --verify-only")
    parser.add_argument(
        "--audit", action="store_true", help="include cargo-audit lockfile findings"
    )
    parser.add_argument(
        "--clean", action="store_true", help="time fresh targets and binary rebuilds"
    )
    parser.add_argument("--frames", type=int, default=480, help="multiple of 240")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.runs < 1 or not 0 < args.frames <= 1_000_000 or args.frames % 240:
        parser.error("use positive runs and whole 240-frame replays up to 1,000,000 frames")
    if len(set(args.clients)) != len(args.clients):
        parser.error("specify each client once")
    if (args.debug and not args.verify_only) or (args.clean and (args.check or args.debug)):
        parser.error("--debug requires --verify-only and --clean requires a release build")
    suffix = "-check" if args.check else "-verify" if args.verify_only else ""
    output = (
        args.output.resolve()
        if args.output
        else ROOT / f"target/benchmarks/{args.mode}{suffix}.json"
    )
    os.chdir(ROOT)  # one toolchain, configuration search path and environment for every client
    rustc = subprocess.check_output([os.environ.get("RUSTC", "rustc"), "-vV"], text=True)
    args.host = next(line.split()[1] for line in rustc.splitlines() if line.startswith("host:"))
    if os.environ.get("CARGO_BUILD_TARGET", args.host) != args.host:
        parser.error("run the harness on the native host without a cross-build target")
    args.target_dir = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target/desktop")).resolve()
    report = {
        "mode": args.mode,
        "host": args.host,
        "rustc": rustc.strip(),
        "clean": args.clean,
        "audit": args.audit,
        "clients_order": list(args.clients),
        "cargo": subprocess.check_output(["cargo", "-V"], text=True).strip(),
        "profile": "dev" if args.debug else "release",
        "environment": {
            k: v
            for k, v in os.environ.items()
            if k.startswith("CARGO_PROFILE_")
            or k.endswith("RUSTFLAGS")
            or k in ("CARGO_BUILD_JOBS", "RUSTC_WRAPPER", "CARGO_INCREMENTAL")
        },
        "clients": {},
    }
    try:
        inventory(args, report)
        if not args.check:
            args.target_dir.mkdir(parents=True, exist_ok=True)
            with tempfile.TemporaryDirectory(prefix="bellwake-", dir=args.target_dir) as temp:
                clients = report["clients"]
                binaries = {ui: build(ui, item, args, temp) for ui, item in clients.items()}
                verify(binaries, clients)
                if not args.verify_only:
                    report.update(runs=args.runs, frames_per_run=args.frames)
                    measure(args, binaries, clients)
        report["complete"] = True
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as error:
        report.update(complete=False, error=str(error))
        raise SystemExit(str(error)) from error
    finally:
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        print(f"Report: {output}")


if __name__ == "__main__":
    main()
