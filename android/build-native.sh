#!/usr/bin/env bash
set -euo pipefail
ndk=${1:?Pass the Android NDK directory}
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target/mobile"
cargo build --locked -p bellwake-mobile --release \
    --target aarch64-linux-android --target x86_64-linux-android
case "$(uname -s)" in
    Darwin) host=darwin-x86_64 ;;
    Linux) host=linux-x86_64 ;;
    *) echo 'Use macOS or Linux x86_64 to build the Android app.' >&2; exit 1 ;;
esac
for abi in arm64-v8a x86_64; do
    if [[ "$abi" == arm64-v8a ]]; then target=aarch64-linux-android; else target=x86_64-linux-android; fi
    out="android/build/native/$abi"
    mkdir -p "$out"
    "$ndk/toolchains/llvm/prebuilt/$host/bin/${target}28-clang" \
        -shared -fPIC -O3 -Wl,-z,defs -Wl,--gc-sections -Wl,-z,max-page-size=16384 \
        -Wl,--exclude-libs,ALL -Icrates/mobile/include android/src/main/jni.c \
        "$CARGO_TARGET_DIR/$target/release/libbellwake_mobile.a" \
        -ljnigraphics -ldl -llog -lunwind -lm -o "$out/libbellwake.so"
done
