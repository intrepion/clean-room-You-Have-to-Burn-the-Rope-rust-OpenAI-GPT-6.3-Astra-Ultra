buildscript {
    dependencies {
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.5.0")
        // Minimum patched versions for transitive Android Gradle plugin dependencies.
        // Constraints let newer plugin versions select newer releases.
        constraints {
            add("classpath", "com.google.guava:guava:33.7.2-jre")
            add("classpath", "org.apache.commons:commons-lang3:3.18.0")
            add("classpath", "org.bitbucket.b_c:jose4j:0.9.6")
            add("classpath", "org.bouncycastle:bcpkix-jdk18on:1.85")
            add("classpath", "org.bouncycastle:bcprov-jdk18on:1.85")
            add("classpath", "org.jdom:jdom2:2.0.6.1")
        }
    }
}

plugins {
    id("com.android.application") version "9.4.1"
}

// Lint resolves a separate tool classpath. Keep these off the app classpath.
dependencies {
    constraints {
        add("androidLintTool", "com.google.guava:guava:33.7.2-jre")
        add("androidLintTool", "org.apache.commons:commons-lang3:3.18.0")
        add("androidLintTool", "org.apache.httpcomponents:httpclient:4.5.14")
        add("androidLintTool", "org.bouncycastle:bcpkix-jdk18on:1.85")
        add("androidLintTool", "org.bouncycastle:bcprov-jdk18on:1.85")
    }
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
