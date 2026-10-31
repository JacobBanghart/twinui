plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

// The Rust side: the Notes crate (state + screen!), built for the device with cargo-ndk, and
// the Kotlin generated from it.
val repoRoot = rootProject.file("../../..")
val crateDir = repoRoot.resolve("examples/notes/core")
val cargoTargetDir = System.getenv("CARGO_TARGET_DIR") ?: repoRoot.resolve("target").path
val rustSources = fileTree(repoRoot) {
    include("Cargo.toml", "Cargo.lock", "crates/**", "examples/notes/core/**")
    exclude("**/target/**", "crates/*/tests/**")
}
// -Ptwinui.abis=x86_64 for a quicker emulator-only build.
val rustAbis = (findProperty("twinui.abis") as String? ?: "arm64-v8a,x86_64").split(",")

val buildRustHost = tasks.register<CargoHostBuild>("buildRustHost") {
    workspace = repoRoot
    sources.from(rustSources)
    crate = "notes-core"
}

val buildRustAndroid = tasks.register<CargoNdkBuild>("buildRustAndroid") {
    workspace = repoRoot
    sources.from(rustSources)
    crate = "notes-core"
    abis = rustAbis
    outputDir = layout.buildDirectory.dir("generated/rustJniLibs")
}

val generateKotlin = tasks.register<GenerateKotlin>("generateTwinuiKotlin") {
    dependsOn(buildRustHost)
    workspace = crateDir
    sources.from(rustSources)
    targetDir = cargoTargetDir
    library = "notes_core"
    crateSrc = crateDir.resolve("src").path
    screensPackage = "dev.twinui.notes"
    bindingsPackage = "dev.twinui.notes.core"
    outputDir = layout.buildDirectory.dir("generated/twinui/kotlin")
}

androidComponents {
    onVariants { variant ->
        variant.sources.jniLibs?.addGeneratedSourceDirectory(buildRustAndroid, CargoNdkBuild::outputDir)
        variant.sources.kotlin?.addGeneratedSourceDirectory(generateKotlin, GenerateKotlin::outputDir)
    }
}

android {
    namespace = "dev.twinui.notes"
    compileSdk = 37

    defaultConfig {
        applicationId = "dev.twinui.notes"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += rustAbis }
    }

    buildFeatures {
        compose = true
    }
}

dependencies {
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.foundation)
    implementation(libs.compose.material3)
    implementation(libs.activity.compose)
    // UniFFI's Kotlin bindings call the Rust library through JNA.
    implementation("${libs.jna.get()}@aar")
}
