#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target/mobile"
export IPHONEOS_DEPLOYMENT_TARGET=16.0

cargo build --locked --release -p bellwake-mobile \
    --target aarch64-apple-ios --target aarch64-apple-ios-sim
mkdir -p ios/Native
rm -rf ios/Native/Bellwake.xcframework
xcodebuild -create-xcframework \
    -library "$CARGO_TARGET_DIR/aarch64-apple-ios/release/libbellwake_mobile.a" \
    -headers "$PWD/crates/mobile/include" \
    -library "$CARGO_TARGET_DIR/aarch64-apple-ios-sim/release/libbellwake_mobile.a" \
    -headers "$PWD/crates/mobile/include" \
    -output "$PWD/ios/Native/Bellwake.xcframework"
cd ios
xcodegen generate
