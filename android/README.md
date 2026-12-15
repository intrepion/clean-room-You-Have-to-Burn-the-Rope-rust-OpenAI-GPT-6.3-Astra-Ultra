# Bellwake on Android

Kotlin owns the activity, controls and display. JNI copies each Rust frame directly into a reusable bitmap. Hold a direction with one finger and tap Jump with another. Restart resets the clock. Switching apps pauses the run.

## Build and install

Use Linux x86-64 or macOS with Bash, stable Rust, JDK 25 LTS and the Android command-line tools. Set `ANDROID_HOME` to the SDK directory. The Gradle wrapper uses Gradle 9.8.1 and Android Gradle Plugin 9.4.1 to stay within the [Kotlin 2.5 compatibility matrix](https://kotlinlang.org/docs/gradle-configure-project.html). The project uses [SDK 37.2](https://developer.android.com/blog/posts/android-17-qpr-2-is-live-in-aosp) and [NDK r30 LTS](https://developer.android.com/ndk/downloads).

From the repository root, run the following commands.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
sdkmanager 'platforms;android-37.2' 'build-tools;36.0.0' 'ndk;30.0.16248370' platform-tools
cd android
./gradlew assembleDebug
./gradlew installDebug
```

Install on an ARM64 device or x86-64 emulator running Android 9 or later. Gradle builds the optimized Rust libraries and JNI adapter before packaging the APK in `android/build/outputs/apk/debug/`.

The default app shows LOCAL and makes no server request. Pass `-PbellwakeServer=https://your-server.example` to Gradle to embed an HTTPS base URL. Discovery runs in the background. ONLINE means the service answered version 1. If the service is unreachable, the app shows OFFLINE and play continues.

## Check on the host

On Linux or macOS with Kotlin 2.5, a JDK, a C compiler and Rust, set `JAVA_HOME` and point `ANDROID_JAR` at the [Android 17 Robolectric jar](https://repo.maven.apache.org/maven2/org/robolectric/android-all/17-robolectric-16653203/android-all-17-robolectric-16653203.jar). Run `android/check.sh` from the repository root. Set `BELLWAKE_TEST_SERVER=http://127.0.0.1:8080` for that command to include discovery against a running server.

This compiles the Kotlin UI, links a host JNI library and exercises touch commands, clock, pause, restart and offline discovery. APK assembly and Android bitmap presentation still require Android tools and a device or emulator.
