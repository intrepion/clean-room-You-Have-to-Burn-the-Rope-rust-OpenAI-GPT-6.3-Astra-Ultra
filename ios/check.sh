#!/usr/bin/env bash
# Host checks do not require Xcode. The Metal and UIKit sources are parsed only.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) == Darwin ]]; then
    # The host tests use URLSession.AsyncBytes on macOS.
    export MACOSX_DEPLOYMENT_TARGET=${MACOSX_DEPLOYMENT_TARGET:-13.0}
fi
compiler=(swiftc -swift-version 6 -parse-as-library)
export CARGO_TARGET_DIR="$PWD/target/mobile"
if [[ ${1:-} == --coverage ]]; then
    export CARGO_TARGET_DIR="$PWD/target/quality/swift-host"
    compiler+=(-profile-generate -profile-coverage-mapping)
elif [[ $# -gt 0 ]]; then
    echo 'Usage: ios/check.sh [--coverage]' >&2
    exit 2
fi
out=$CARGO_TARGET_DIR
cargo build --locked -p bellwake-mobile --release
swiftc -frontend -parse ios/Sources/*.swift
"${compiler[@]}" -import-objc-header crates/mobile/include/bellwake.h \
    ios/Sources/Run.swift ios/Tests/Bridge.swift -L"$out/release" \
    -lbellwake_mobile -o "$out/swift-bridge"
LLVM_PROFILE_FILE="$out/bridge.profraw" "$out/swift-bridge"
"${compiler[@]}" ios/Sources/Discovery.swift ios/Tests/Offline.swift -o "$out/swift-offline"
LLVM_PROFILE_FILE="$out/offline.profraw" "$out/swift-offline"

[[ ${1:-} == --coverage ]] || exit 0
if [[ $(uname -s) == Darwin ]]; then
    tools=$(dirname "$(xcrun --find llvm-cov)")
else
    tools=$(dirname "$(readlink -f "$(command -v swiftc)")")
fi
"$tools/llvm-profdata" merge -sparse "$out/bridge.profraw" "$out/offline.profraw" -o "$out/swift.profdata"
inputs=(-instr-profile="$out/swift.profdata" "$out/swift-bridge" -object="$out/swift-offline" -sources ios/Sources)
"$tools/llvm-cov" show -show-line-counts-or-regions "${inputs[@]}" > "$out/sources.txt"
"$tools/llvm-cov" export -summary-only "${inputs[@]}" > "$out/summary.json"
python3 - "$out" <<'PY'
import json
import sys
from pathlib import Path

out = Path(sys.argv[1])
data = json.loads((out / "summary.json").read_text())["data"][0]
files = {Path(f["filename"]).name for f in data["files"]}
expected = {f.name for f in Path("ios/Sources").glob("*.swift")} - {"App.swift", "GameView.swift"}
if files != expected:
    raise SystemExit(f"Unexpected Swift coverage sources: {files}, expected {expected}")
counts = {key: [data["totals"][key]["covered"], data["totals"][key]["count"]]
          for key in ("lines", "branches", "regions")}
# Swift can emit region records without reporting any of the decisions as branches.
if counts["branches"] == [0, 0]:
    counts["branches"] = None
report = json.dumps({"swift/host": counts})
(out.parent / "swift.json").write_text(report + "\n")
print(report)
PY
