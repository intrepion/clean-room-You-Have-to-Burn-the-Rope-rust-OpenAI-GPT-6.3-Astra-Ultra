#!/usr/bin/env bash
# Compile the full UI and exercise the real JNI lifecycle on a host JVM.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${JAVA_HOME:?Set JAVA_HOME to the JDK directory}"
export CARGO_TARGET_DIR="$PWD/target/mobile"
compiler=(cc)
case "$(uname -s)" in
    Darwin) host=darwin; ext=dylib ;;
    Linux) host=linux; ext=so ;;
esac

# Keep host-only test dependencies off the application's classpath.
fetch_jar() {
    local path=$1 digest=$2 dest=$3
    if [[ ! -f $dest ]]; then
        curl --fail --silent --show-error --location --retry 3 \
            "https://repo.maven.apache.org/maven2/$path" -o "$dest.download"
        printf '%s  %s\n' "$digest" "$dest.download" | sha256sum -c -
        mv "$dest.download" "$dest"
    else
        printf '%s  %s\n' "$digest" "$dest" | sha256sum -c -
    fi
}

if [[ ${1:-} == --coverage ]]; then
    if [[ $host != linux ]]; then
        echo 'JNI coverage requires Linux with GCC and gcov.' >&2
        exit 2
    fi
    export CARGO_TARGET_DIR="$PWD/target/quality/android-host"
    mkdir -p "$CARGO_TARGET_DIR"
    ANDROID_JAR="$CARGO_TARGET_DIR/android-all.jar"
    fetch_jar org/robolectric/android-all/17-robolectric-16653203/android-all-17-robolectric-16653203.jar \
        60f983b8bf180fa0790596c22a130c79ecf18b6d991b719de23100d4d6ff61a1 "$ANDROID_JAR"
    fetch_jar org/jacoco/org.jacoco.agent/0.8.16/org.jacoco.agent-0.8.16-runtime.jar \
        37ae2f374ad77e85c59c6e5b46565226c3ac3cb460ac19de0bcb844ac2f43e33 "$CARGO_TARGET_DIR/agent.jar"
    fetch_jar org/jacoco/org.jacoco.cli/0.8.16/org.jacoco.cli-0.8.16-nodeps.jar \
        1f2a806225623fbd9f53d1ee0e42a6975323de0adebe01c12fc464ed147d756a "$CARGO_TARGET_DIR/cli.jar"
    compiler=(gcc --coverage)
    # gcov otherwise accumulates counts across test runs.
    python3 -c 'from pathlib import Path; import sys; Path(sys.argv[1]).unlink(missing_ok=True)' \
        "$CARGO_TARGET_DIR/jni.gcda"
elif [[ $# -gt 0 ]]; then
    echo 'Usage: android/check.sh [--coverage]' >&2
    exit 2
fi
: "${ANDROID_JAR:?Set ANDROID_JAR to the Robolectric android-all jar}"

out=$CARGO_TARGET_DIR
cargo build --locked -p bellwake-mobile --release
"${compiler[@]}" -Icrates/mobile/include -I"$JAVA_HOME/include" -I"$JAVA_HOME/include/$host" \
    -fPIC -c android/src/main/jni.c -o "$out/jni.o"
"${compiler[@]}" -shared "$out/jni.o" "$out/release/libbellwake_mobile.a" -o "$out/libbellwake.$ext"
kotlinc -cp "$ANDROID_JAR" android/src/main/kotlin android/tests -include-runtime -d "$out/android.jar"
for test in BridgeKt OfflineKt; do
    jvm=(java --enable-native-access=ALL-UNNAMED -Djava.library.path="$out")
    if [[ ${1:-} == --coverage ]]; then
        jvm+=("-javaagent:$out/agent.jar=destfile=$out/$test.exec,append=false,includes=dev.intrepion.bellwake.*")
    fi
    "${jvm[@]}" -cp "$out/android.jar:$ANDROID_JAR" "dev.intrepion.bellwake.$test"
done

if [[ ${1:-} == --coverage ]]; then
    python3 android/host_coverage.py "$out"
fi
