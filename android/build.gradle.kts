buildscript {
    dependencies {
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.5.0")
    }
}

plugins {
    id("com.android.application") version "9.4.1"
}

android {
    namespace = "dev.intrepion.bellwake"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "dev.intrepion.bellwake"
        minSdk = 28
        targetSdk = 37
        versionCode = 1
        versionName = "0.1.0"
        manifestPlaceholders["bellwakeServer"] = providers.gradleProperty("bellwakeServer").getOrElse("local")
    }

    sourceSets["main"].jniLibs.directories.add("build/native")
}

val nativeLibrary = tasks.register<Exec>("buildNative") {
    inputs.files("../Cargo.toml", "../Cargo.lock", "build-native.sh", "src/main/jni.c")
    inputs.dir("../crates/mobile")
    inputs.dir("../crates/game")
    outputs.dir(layout.buildDirectory.dir("native"))
    commandLine("bash", "build-native.sh", androidComponents.sdkComponents.ndkDirectory.get().asFile)
}
tasks.named("preBuild").configure { dependsOn(nativeLibrary) }
