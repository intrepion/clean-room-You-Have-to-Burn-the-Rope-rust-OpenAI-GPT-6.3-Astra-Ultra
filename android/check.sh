#!/usr/bin/env bash
# Compile the full UI and exercise the real JNI lifecycle on a host JVM.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target/mobile"
: "${JAVA_HOME:?Set JAVA_HOME to the JDK directory}"
: "${ANDROID_JAR:?Set ANDROID_JAR to the Robolectric android-all jar}"
cargo build --locked -p bellwake-mobile --release
case "$(uname -s)" in
    Darwin) host=darwin; ext=dylib ;;
    Linux) host=linux; ext=so ;;
esac
cc -Icrates/mobile/include -I"$JAVA_HOME/include" -I"$JAVA_HOME/include/$host" -fPIC -shared \
    android/src/main/jni.c "$CARGO_TARGET_DIR/release/libbellwake_mobile.a" \
    -o "$CARGO_TARGET_DIR/libbellwake.$ext"
kotlinc -cp "$ANDROID_JAR" android/src/main/kotlin android/tests -include-runtime \
    -d "$CARGO_TARGET_DIR/android.jar"
for test in BridgeKt OfflineKt; do
    java --enable-native-access=ALL-UNNAMED -Djava.library.path="$CARGO_TARGET_DIR" \
        -cp "$CARGO_TARGET_DIR/android.jar:$ANDROID_JAR" "dev.intrepion.bellwake.$test"
done
