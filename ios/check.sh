#!/usr/bin/env bash
# Host checks do not require Xcode. The Metal and UIKit sources are parsed only.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target/mobile"
cargo build --locked -p bellwake-mobile --release
swiftc -frontend -parse ios/Sources/*.swift
swiftc -swift-version 6 -parse-as-library -import-objc-header crates/mobile/include/bellwake.h \
    ios/Sources/Run.swift ios/Tests/Bridge.swift -L"$CARGO_TARGET_DIR/release" \
    -lbellwake_mobile -o "$CARGO_TARGET_DIR/swift-bridge"
"$CARGO_TARGET_DIR/swift-bridge"
swiftc -swift-version 6 -parse-as-library ios/Sources/Discovery.swift ios/Tests/Offline.swift \
    -o "$CARGO_TARGET_DIR/swift-offline"
"$CARGO_TARGET_DIR/swift-offline"
