"""Collect native LLVM line/branch coverage of product Rust in all seven workspaces."""

import json
import os
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target/quality"
REPORT = OUT / "rust"
NIGHTLY = "nightly-2026-12-16"


def cargo(*args):
    binaries = {}
    command = ["cargo", *args, "--locked", "--message-format=json-render-diagnostics"]
    run = subprocess.run(command, check=False, stdout=subprocess.PIPE)
    for line in run.stdout.splitlines():
        # cargo test also prints the test binaries' output.
        if line.startswith(b'{"reason":'):
            msg = json.loads(line)
            if msg.get("executable"):
                binaries[Path(msg["executable"])] = msg["target"]["kind"]
        elif run.returncode:
            print(line.decode(errors="replace"))
    run.check_returncode()
    if not binaries:
        raise ValueError(f"No Cargo executables for {args}")
    return binaries


def exercise():
    binaries = cargo("test", "--workspace", "--all-features", "--tests")
    for file in binaries:
        if file.name == "bellwake-gpui":
            subprocess.run([file, "--verify-replay"], check=True, timeout=90)
    # Cover the six independent entry points and their resolved adapters too.
    for manifest in sorted(ROOT.glob("clients/desktop-*/Cargo.toml")):
        built = cargo("build", "--manifest-path", manifest)
        (binary,) = built
        subprocess.run([binary, "--verify-replay"], check=True, timeout=90)
        binaries.update(built)
    # Smoke-test presentation including cache hits and misses. Discard all timing
    # data from these instrumented processes. Performance runs in a separate job.
    launcher = next(path for path in binaries if path.name == "bellwake")
    for mode in ("raw", "none"):
        subprocess.run(
            [launcher, "--ui", mode, "--bench", "60"],
            check=True,
            stdout=subprocess.DEVNULL,
            timeout=90,
        )
    # LLVM uses the first matching coverage map for an unmangled export.
    # Prefer the ABI exercised by integration tests to the empty libtest copy.
    return sorted(binaries, key=lambda file: (binaries[file] != ["test"], file))


def component(path):
    _top, crate, _, *name = path.parts
    if crate == "game" and name != ["lib.rs"]:
        return "rust/game-art"
    if crate == "desktop-core" and name[0] in ("winit.rs", "metrics.rs"):
        return "rust/presentation"
    return f"rust/{crate}"


def summarize(files):
    expected = {path for top in ("clients", "crates") for path in Path(top).glob("*/src/**/*.rs")}
    measured = set()
    groups = {}
    for file in files:
        path = Path(file["filename"]).resolve()
        if not path.is_relative_to(ROOT) or path.relative_to(ROOT) not in expected:
            continue
        path = path.relative_to(ROOT)
        measured.add(path)
        bucket = groups.setdefault(component(path), {"lines": [0, 0], "branches": [0, 0]})
        for key, pair in bucket.items():
            stats = file["summary"][key]
            pair[0] += stats["covered"]
            pair[1] += stats["count"]
    if expected - measured:
        raise ValueError(f"No coverage data for {sorted(expected - measured)}")
    if not groups["rust/game"]["branches"][1]:
        raise ValueError("Rust branch instrumentation is missing")
    return groups


def main():
    os.chdir(ROOT)
    REPORT.mkdir(parents=True, exist_ok=True)
    os.environ.update(
        RUSTUP_TOOLCHAIN=os.environ.get("COVERAGE_TOOLCHAIN", NIGHTLY),
        CARGO_TARGET_DIR=os.environ.get("COVERAGE_TARGET_DIR", str(OUT / "rust-build")),
        RUSTC_WRAPPER=str(Path(__file__).with_name("instrument-rust.sh").resolve()),
        BELLWAKE_FRAME_DIR=str(REPORT / "frames"),
    )
    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    version = subprocess.check_output(["rustc", "-vV"], text=True)
    host = next(line.split()[1] for line in version.splitlines() if line.startswith("host:"))
    tools = sysroot / "lib/rustlib" / host / "bin"
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        os.environ["LLVM_PROFILE_FILE"] = f"{tmp}/%p-%m.profraw"
        binaries = exercise()
        data = Path(tmp) / "combined.profdata"
        subprocess.run([tools / "llvm-profdata", "merge", "-sparse", tmp, "-o", data], check=True)
        sources = [path for top in ("crates", "clients") for path in Path(top).glob("*/src")]
        args = [
            binaries[0],
            *(f"-object={path}" for path in binaries[1:]),
            f"-instr-profile={data}",
            "-sources",
            *sources,
        ]
        output = subprocess.check_output([tools / "llvm-cov", "export", "-summary-only", *args])
        (REPORT / "details.json").write_bytes(output)
        results = summarize(json.loads(output)["data"][0]["files"])
        subprocess.run(
            [
                tools / "llvm-cov",
                "show",
                "-show-branches=count",
                "-format=html",
                f"-output-dir={REPORT / 'html'}",
                *args,
            ],
            check=True,
        )
        text = json.dumps(results, indent=2, sort_keys=True)
        (OUT / "rust.json").write_text(text + "\n")
        print(text)


if __name__ == "__main__":
    main()
