//! The Android app: a Gradle project generated under target/twinui/<app>/android, never
//! edited by hand. Modules:
//!
//! - `:bindings`: UniFFI's Kotlin for every crate in the library (JNA).
//! - one per capability (`:twinui`, `:twinui-notifications`, …): its adapter sources and
//!   manifest, copied from the crate's android/ directory. Android's manifest merger adds their
//!   permissions, services and receivers to the app.
//! - `:app`: the generated screens, application class and activity, and the Rust libraries.

use std::path::{Path, PathBuf};

use camino::Utf8PathBuf;

use crate::project::Project;
use crate::util::{kotlin_str, mirror, run, write, xml};

pub(crate) const AGP: &str = "9.4.1";
pub(crate) const KOTLIN: &str = "2.4.20";
pub(crate) const COMPOSE_BOM: &str = "2026.09.00";
pub(crate) const ACTIVITY_COMPOSE: &str = "1.13.0";
pub(crate) const CORE_KTX: &str = "1.18.0";
pub(crate) const LIFECYCLE: &str = "2.9.4";
pub(crate) const JNA: &str = "5.17.0";
pub(crate) const COMPILE_SDK: u32 = 37;
pub(crate) const TARGET_SDK: u32 = 36;

const GRADLEW: &[u8] = include_bytes!("../templates/android/gradlew");
const WRAPPER_JAR: &[u8] = include_bytes!("../templates/android/gradle/wrapper/gradle-wrapper.jar");
pub(crate) const WRAPPER_PROPERTIES: &[u8] = include_bytes!("../templates/android/gradle/wrapper/gradle-wrapper.properties");

pub struct Options {
    pub abis: Vec<String>,
    pub release: bool,
}

/// Builds the Rust libraries and writes the Gradle project; returns its directory.
pub fn generate(project: &Project, options: &Options) -> Result<PathBuf, String> {
    project.check_natives("android/kotlin", "fun", twinui_dsl::kotlin::native_stubs)?;
    let pins = crate::pins::load(&project.config.sections)?;
    let out = project.out_dir("android");
    let package = project.package.as_str();

    // The host library, which the bindings are generated from, and the device libraries.
    run(&project.dir, "cargo", &["build", "-p", package, "--lib"])?;
    let jni_libs = out.join("app/src/main/jniLibs");
    let mut ndk = vec!["ndk"];
    for abi in &options.abis {
        ndk.extend(["-t", abi.as_str()]);
    }
    let jni_libs_arg = jni_libs.to_string_lossy().into_owned();
    ndk.extend(["-o", &jni_libs_arg, "build", "-p", package, "--lib", "--release"]);
    run(&project.dir, "cargo", &ndk)?;
    // cargo-ndk copies every cdylib the build made, a dependency's too (nijii-core's: 2.3 MB per
    // ABI). The app's library links them in statically and every binding loads it, so only it
    // (and the C++ runtime, if one came) ships.
    let keep = [format!("lib{}.so", project.lib), "libc++_shared.so".to_string()];
    for abi_dir in std::fs::read_dir(&jni_libs).map_err(|e| format!("{}: {e}", jni_libs.display()))?.flatten() {
        for lib in std::fs::read_dir(abi_dir.path()).into_iter().flatten().flatten() {
            let name = lib.file_name().to_string_lossy().into_owned();
            if name.ends_with(".so") && !keep.contains(&name) {
                std::fs::remove_file(lib.path()).map_err(|e| format!("{}: {e}", lib.path().display()))?;
            }
        }
    }

    bindings(project, &out.join("bindings/src/main/kotlin"))?;
    write(&out.join("bindings/build.gradle.kts"), library_module("dev.twinui.bindings", project.config.app.min_sdk, false, &[
        format!("api(\"net.java.dev.jna:jna:{JNA}@aar\")"),
    ]))?;
    write(&out.join("bindings/src/main/AndroidManifest.xml"), "<manifest />\n")?;

    for capability in &project.capabilities {
        let module = out.join(capability.module());
        let native = capability.dir.join("android");
        mirror(&native.join("kotlin"), &module.join("src/main/kotlin"))?;
        mirror(&native.join("res"), &module.join("src/main/res"))?;
        let manifest = std::fs::read(native.join("AndroidManifest.xml")).unwrap_or_else(|_| b"<manifest />\n".to_vec());
        write(&module.join("src/main/AndroidManifest.xml"), manifest)?;
        let namespace = capability.meta.android_namespace.clone().unwrap_or_else(|| format!("dev.twinui.{}", capability.crate_name));
        let mut deps = vec![
            "api(project(\":bindings\"))".to_string(),
            format!("implementation(\"androidx.core:core-ktx:{CORE_KTX}\")"),
        ];
        if capability.package != "twinui" {
            deps.push("implementation(project(\":twinui\"))".into());
        }
        if capability.meta.android_compose {
            deps.extend(compose_dependencies());
        }
        deps.extend(capability.meta.android_dependencies.iter().map(|d| format!("implementation({})", kotlin_str(d))));
        // R8 rules the app needs for it (classes only native code reaches), kept by the app's shrinker.
        let rules = std::fs::read(native.join("proguard-rules.pro")).ok();
        if let Some(rules) = &rules {
            write(&module.join("proguard-rules.pro"), rules)?;
        }
        let mut gradle = library_module(&namespace, project.config.app.min_sdk, capability.meta.android_compose, &deps);
        if rules.is_some() {
            gradle = gradle.replacen("        minSdk = ", "        consumerProguardFiles(\"proguard-rules.pro\")\n        minSdk = ", 1);
        }
        write(&module.join("build.gradle.kts"), gradle)?;
    }

    // The app's own native views, in the app module beside the screens (outside their package
    // directory, which holds only what's generated).
    mirror(&project.dir.join("android/kotlin"), &out.join("app/src/main/kotlin/native"))?;
    app_module(project, options, &pins, &out.join("app"))?;

    let modules: Vec<String> = ["app", "bindings"]
        .iter()
        .map(|m| format!("\":{m}\""))
        .chain(project.capabilities.iter().map(|c| format!("\":{}\"", c.module())))
        .collect();
    // Capabilities' own Maven repositories, after Google's and Maven Central.
    let mut repositories: Vec<&str> = project.capabilities.iter().flat_map(|c| &c.meta.android_repositories).map(String::as_str).collect();
    repositories.dedup();
    let repositories: String = repositories.iter().map(|url| format!("        maven {{ url = uri({}) }}\n", kotlin_str(url))).collect();
    write(&out.join("settings.gradle.kts"), format!(
        "{HEADER}\npluginManagement {{\n    repositories {{\n        google()\n        mavenCentral()\n        gradlePluginPortal()\n    }}\n}}\n\n\
         dependencyResolutionManagement {{\n    repositories {{\n        google()\n        mavenCentral()\n{repositories}    }}\n}}\n\n\
         rootProject.name = {}\ninclude({})\n",
        kotlin_str(package),
        modules.join(", ")
    ))?;
    write(&out.join("build.gradle.kts"), format!(
        "{HEADER}\nplugins {{\n    id(\"com.android.application\") version \"{AGP}\" apply false\n    id(\"com.android.library\") version \"{AGP}\" apply false\n    \
         id(\"org.jetbrains.kotlin.plugin.compose\") version \"{KOTLIN}\" apply false\n}}\n"
    ))?;
    write(&out.join("gradle.properties"), "# Generated by twinui. Do not edit.\norg.gradle.jvmargs=-Xmx3g -Dfile.encoding=UTF-8\norg.gradle.caching=true\nandroid.useAndroidX=true\n")?;
    write(&out.join("gradlew"), GRADLEW)?;
    set_executable(&out.join("gradlew"))?;
    write(&out.join("gradle/wrapper/gradle-wrapper.jar"), WRAPPER_JAR)?;
    write(&out.join("gradle/wrapper/gradle-wrapper.properties"), WRAPPER_PROPERTIES)?;
    eprintln!("twinui: Android project in {}", out.display());
    Ok(out)
}

/// Builds the APK (and with --release, the AAB too); returns the APK's path.
pub fn build(project: &Project, options: &Options) -> Result<PathBuf, String> {
    let out = generate(project, options)?;
    if options.release {
        if std::env::var_os("TWINUI_KEYSTORE").is_none() {
            eprintln!("twinui: TWINUI_KEYSTORE isn't set: the release build is signed with the debug key (fine for testing, not for a store)");
        }
        run(&out, "./gradlew", &["-q", "--console=plain", ":app:assembleRelease", ":app:bundleRelease"])?;
        eprintln!("twinui: {}", out.join("app/build/outputs/bundle/release/app-release.aab").display());
        Ok(out.join("app/build/outputs/apk/release/app-release.apk"))
    } else {
        run(&out, "./gradlew", &["-q", "--console=plain", ":app:assembleDebug"])?;
        Ok(out.join("app/build/outputs/apk/debug/app-debug.apk"))
    }
}

/// Builds, installs and starts the app on a device or emulator.
pub fn run_app(project: &Project, options: &Options, serial: Option<&str>) -> Result<(), String> {
    let apk = build(project, options)?;
    let adb = std::env::var("ANDROID_HOME").map(|home| format!("{home}/platform-tools/adb")).unwrap_or_else(|_| "adb".into());
    let mut target = Vec::new();
    if let Some(serial) = serial {
        target.extend(["-s", serial]);
    }
    let apk = apk.to_string_lossy().into_owned();
    let mut install = target.clone();
    install.extend(["install", "-r", apk.as_str()]);
    run(&project.dir, &adb, &install)?;
    let activity = format!("{}/.MainActivity", project.config.app.id);
    let mut start = target;
    start.extend(["shell", "am", "start", "-n", activity.as_str()]);
    run(&project.dir, &adb, &start)
}

/// UniFFI's Kotlin for every crate in the library, from the host build's metadata.
fn bindings(project: &Project, out: &Path) -> Result<(), String> {
    let generated = project.out_dir("bindings-kotlin");
    let _ = std::fs::remove_dir_all(&generated);
    uniffi::generate(uniffi::GenerateOptions {
        languages: vec![uniffi::TargetLanguage::Kotlin],
        source: utf8(&project.host_library())?,
        out_dir: utf8(&generated)?,
        config_override: None,
        format: false,
        crate_filter: None,
        metadata_no_deps: false,
    })
    .map_err(|e| format!("uniffi bindings: {e:#}"))?;
    mirror(&generated, out)
}

/// The UniFFI components whose generated Kotlin loads a library other than `lib`.
fn foreign_components(bindings: &Path, lib: &str) -> Vec<String> {
    let mut files = Vec::new();
    let mut dirs = vec![bindings.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "kt") {
                files.push(path);
            }
        }
    }
    let mut out = Vec::new();
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        // fun findLibraryName(componentName) { …; return "<library>" } … findLibraryName(componentName = "<component>")
        let Some(start) = text.find("fun findLibraryName(") else { continue };
        let library = text[start..].split("return \"").nth(1).and_then(|r| r.split('"').next());
        let component = text.split("findLibraryName(componentName = \"").nth(1).and_then(|r| r.split('"').next());
        if let (Some(library), Some(component)) = (library, component) {
            if library != lib && !out.iter().any(|c| c == component) {
                out.push(component.to_string());
            }
        }
    }
    out.sort();
    out
}

fn app_module(project: &Project, options: &Options, pins: &[crate::pins::Pins], dir: &Path) -> Result<(), String> {
    let app = &project.config.app;
    let source = dir.join("src/main/kotlin").join(app.id.replace('.', "/"));

    // The screens, in the app's package, against its bindings.
    let kotlin = twinui_dsl::KotlinOptions {
        package: app.id.clone(),
        bindings_package: format!("uniffi.{}", project.lib),
        library: project.lib.clone(),
    };
    let mut generated = Vec::new();
    for screen in &project.screens {
        let file = source.join(format!("{}Screen.kt", screen.name));
        write(&file, twinui_dsl::kotlin::emit(screen, &kotlin))?;
        generated.push(file);
    }

    let tokens = source.join("Tokens.kt");
    write(&tokens, twinui_dsl::theme::emit_kotlin(&project.theme, &app.id))?;
    generated.push(tokens);

    let installs: String = project
        .capabilities
        .iter()
        .filter_map(|c| c.meta.android_install.as_ref())
        .map(|install| format!("        {install}(this)\n"))
        .collect();
    // The app's own start (twinui.toml `start`), last: the runtime's facts are in by then.
    let start = app.start.as_ref().map_or(String::new(), |f| {
        format!("        uniffi.{}.{}()\n", project.lib, twinui_dsl::text::camel(f))
    });
    let installs = installs + &start;
    // A dependency's bindings load the library its own uniffi.toml names (nijii-core's,
    // "nijii_core"), which the app doesn't ship: its code is in the app's library. Point them
    // there, so there's one copy of the code and of its state.
    let bindings_dir = dir.parent().map(|d| d.join("bindings/src/main/kotlin")).unwrap_or_default();
    let overrides: String = foreign_components(&bindings_dir, &project.lib)
        .iter()
        .map(|component| {
            format!(
                "        System.setProperty({}, {})\n",
                kotlin_str(&format!("uniffi.component.{component}.libraryOverride")),
                kotlin_str(&project.lib)
            )
        })
        .collect();
    let application = source.join("TwinApplication.kt");
    write(&application, format!(
        "{HEADER}package {id}\n\nimport android.app.Application\nimport dev.twinui.runtime.TwinNative\n\n\
         /** Loads the Rust library and installs each capability before anything else runs. */\n\
         class TwinApplication : Application() {{\n    override fun onCreate() {{\n        super.onCreate()\n{overrides}        TwinNative.load({lib})\n{installs}    }}\n}}\n",
        id = app.id,
        lib = kotlin_str(&project.lib),
    ))?;
    // Every screen is a route; the host shows the top of the Rust navigation stack.
    let routes: String = project
        .screens
        .iter()
        .map(|screen| format!("            {} -> {}Screen(modifier)\n", kotlin_str(&screen.name.to_string()), screen.name))
        .collect();
    let host = source.join("TwinNavHost.kt");
    write(&host, format!(
        "{HEADER}package {id}\n\nimport androidx.activity.compose.BackHandler\nimport androidx.compose.animation.AnimatedContent\n\
         import androidx.compose.material3.Text\nimport androidx.compose.runtime.Composable\nimport androidx.compose.ui.Modifier\n\
         import dev.twinui.runtime.TwinNavigation\nimport uniffi.twinui.navigationBack\n\n\
         /** The screen on top of the Rust navigation stack; the system back gesture pops it. */\n@Composable\n\
         fun TwinNavHost(modifier: Modifier = Modifier) {{\n    val stack = TwinNavigation.stack\n    BackHandler(enabled = stack.size > 1) {{ navigationBack() }}\n    \
         AnimatedContent(targetState = stack.lastOrNull() ?: {root}, label = \"twinui navigation\") {{ route ->\n        when (route) {{\n{routes}            \
         else -> Text(\"No screen named $route\")\n        }}\n    }}\n}}\n",
        id = app.id,
        root = kotlin_str(&app.root),
    ))?;
    let activity = source.join("MainActivity.kt");
    write(&activity, format!(
        "{HEADER}package {id}\n\nimport android.content.Intent\nimport android.os.Bundle\nimport androidx.activity.ComponentActivity\n\
         import androidx.activity.compose.setContent\nimport androidx.activity.enableEdgeToEdge\nimport androidx.compose.foundation.layout.fillMaxSize\n\
         import androidx.compose.foundation.layout.WindowInsets\nimport androidx.compose.foundation.layout.WindowInsetsSides\nimport androidx.compose.foundation.layout.only\nimport androidx.compose.foundation.layout.safeDrawing\nimport androidx.compose.foundation.layout.windowInsetsPadding\nimport androidx.compose.material3.MaterialTheme\nimport androidx.compose.material3.Surface\nimport androidx.compose.ui.ExperimentalComposeUiApi\nimport androidx.compose.ui.Modifier\n\
         import androidx.compose.ui.semantics.semantics\nimport androidx.compose.ui.semantics.testTagsAsResourceId\n\
         import dev.twinui.runtime.TwinNavigation\nimport dev.twinui.runtime.TwinRuntime\nimport dev.twinui.runtime.TwinTheme\n\n\
         // Edge to edge: the top and sides here; each screen clears the navigation bar itself (scrolling\n// content runs on under it).\n// Test tags (screen! `id:`) as resource ids, so uiautomator and Maestro find them.\n@OptIn(ExperimentalComposeUiApi::class)\nclass MainActivity : ComponentActivity() {{\n    override fun onCreate(savedInstanceState: Bundle?) {{\n        enableEdgeToEdge()\n        super.onCreate(savedInstanceState)\n        \
         TwinNavigation.start({root})\n        setContent {{\n            TwinTheme(dynamicColor = Tokens.DYNAMIC_COLOR, scheme = {{ Tokens.colorScheme(it) }}, typography = {{ Tokens.typography(it) }}) {{\n                Surface(Modifier.fillMaxSize().semantics {{ testTagsAsResourceId = true }}, color = MaterialTheme.colorScheme.background) {{\n                    TwinNavHost(Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)))\n                }}\n            }}\n        }}\n    }}\n\n    \
         override fun onNewIntent(intent: Intent) {{\n        super.onNewIntent(intent)\n        setIntent(intent)\n        TwinRuntime.deliver(intent)\n    }}\n}}\n",
        id = app.id,
        root = kotlin_str(&app.root),
    ))?;
    generated.extend([application, activity, host]);
    // Screens that were removed since the last build.
    let mut existing = Vec::new();
    if source.is_dir() {
        crate::util::files(&source, &mut existing).map_err(|e| format!("{}: {e}", source.display()))?;
    }
    for stale in existing.iter().filter(|f| !generated.contains(f)) {
        let _ = std::fs::remove_file(stale);
    }

    // The icon: an adaptive icon (minSdk 26). Launchers show the middle 72 of its 108 dp, so the
    // image is inset into that, on the icon-background color.
    let res = dir.join("src/main/res");
    let icon = match project.icon() {
        Some(path) => {
            let png = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            write(&res.join("drawable-nodpi/twin_icon_foreground.png"), png)?;
            write(&res.join("mipmap-anydpi-v26/ic_launcher.xml"), "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by twinui. Do not edit. -->\n\
                <adaptive-icon xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <background android:drawable=\"@color/twin_icon_background\" />\n    \
                <foreground>\n        <inset android:drawable=\"@drawable/twin_icon_foreground\" android:inset=\"16.7%\" />\n    </foreground>\n</adaptive-icon>\n")?;
            write(&res.join("values/twin_icon.xml"), format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by twinui. Do not edit. -->\n<resources>\n    <color name=\"twin_icon_background\">{}</color>\n</resources>\n",
                xml(&app.icon_background)
            ))?;
            "\n        android:icon=\"@mipmap/ic_launcher\"\n        android:roundIcon=\"@mipmap/ic_launcher\""
        }
        None => {
            for icon in ["drawable-nodpi/twin_icon_foreground.png", "mipmap-anydpi-v26/ic_launcher.xml", "values/twin_icon.xml"] {
                let _ = std::fs::remove_file(res.join(icon));
            }
            ""
        }
    };
    // The screens' Image assets, as drawables named after them.
    for asset in project.screens.iter().flat_map(|s| s.assets()) {
        let path = project.dir.join("assets").join(&asset.file);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let ext = asset.file.rsplit('.').next().unwrap_or("png").to_ascii_lowercase().replace("jpeg", "jpg");
        write(&res.join(format!("drawable-nodpi/{}.{ext}", asset.resource)), bytes)?;
    }
    let label = languages(project, dir)?;
    // Certificate pins (twinui.toml [[http.pins]]): the network security config, which
    // HttpURLConnection enforces and twinui-http's adapter reads back for the Rust client.
    // It replaces any a library declares (rustls-platform-verifier's), so capabilities add what
    // theirs needed in android/network-security.xml.
    let security = res.join(format!("xml/{}.xml", crate::pins::ANDROID_CONFIG));
    let (tools, security_attribute) = if pins.is_empty() {
        let _ = std::fs::remove_file(&security);
        ("", String::new())
    } else {
        let mut extra = Vec::new();
        for capability in &project.capabilities {
            let path = capability.dir.join("android/network-security.xml");
            let Ok(document) = std::fs::read_to_string(&path) else { continue };
            let fragment = crate::pins::fragment(&document).ok_or_else(|| format!("{}: no <network-security-config>", path.display()))?;
            extra.push((capability.package.clone(), fragment.to_owned()));
        }
        write(&security, crate::pins::android_config(pins, &extra)?)?;
        (
            " xmlns:tools=\"http://schemas.android.com/tools\"",
            format!("\n        android:networkSecurityConfig=\"@xml/{}\"\n        tools:replace=\"android:networkSecurityConfig\"", crate::pins::ANDROID_CONFIG),
        )
    };
    // R8 keeps what JNA and the UniFFI bindings reach by reflection, and the JNI entry points.
    write(&dir.join("proguard-rules.pro"), "# Generated by twinui. Do not edit.\n-keep class com.sun.jna.** { *; }\n-keep class * implements com.sun.jna.** { *; }\n\
        -keep class uniffi.** { *; }\n-keepclasseswithmembernames class * { native <methods>; }\n-dontwarn java.awt.**\n")?;
    write(&dir.join("src/main/AndroidManifest.xml"), format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by twinui. Do not edit. -->\n\
         <manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"{tools}>\n    <application\n        android:name=\".TwinApplication\"\n        \
         android:label=\"{label}\"{icon}{locales}{security_attribute}\n        android:supportsRtl=\"true\"\n        android:theme=\"@android:style/Theme.Material.NoActionBar\">\n        <activity\n            android:name=\".MainActivity\"\n            \
         android:exported=\"true\"\n            android:launchMode=\"singleTop\"\n            android:windowSoftInputMode=\"adjustResize\">\n            <intent-filter>\n                \
         <action android:name=\"android.intent.action.MAIN\" />\n                <category android:name=\"android.intent.category.LAUNCHER\" />\n            </intent-filter>\n{links}        \
         </activity>\n    </application>\n</manifest>\n",
        locales = if project.catalog.is_some() { "\n        android:localeConfig=\"@xml/locales_config\"" } else { "" },
        links = app.links.iter().map(|scheme| format!(
            "            <intent-filter>\n                <action android:name=\"android.intent.action.VIEW\" />\n                \
             <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                \
             <data android:scheme=\"{}\" />\n            </intent-filter>\n", xml(scheme))).collect::<String>(),
    ))?;

    // What the capabilities' manifests ask the app for, from twinui.toml.
    let mut placeholders = Vec::new();
    for capability in &project.capabilities {
        for (placeholder, key) in &capability.meta.android_placeholders {
            let value = project.setting(capability, key, "the Android manifest needs it")?;
            // The merger substitutes into the parsed attribute: no XML escaping.
            placeholders.push(format!("        manifestPlaceholders[{}] = {}\n", kotlin_str(placeholder), kotlin_str(&value)));
        }
    }
    let mut deps: Vec<String> = ["bindings"]
        .iter()
        .map(|m| m.to_string())
        .chain(project.capabilities.iter().map(|c| c.module().to_string()))
        .map(|m| format!("implementation(project(\":{m}\"))"))
        .collect();
    deps.extend(compose_dependencies());
    if project.screens.iter().any(|s| s.uses_extended_icons()) {
        // An Icon outside the core set: the extended library (R8 keeps only the icons used).
        deps.push("implementation(\"androidx.compose.material:material-icons-extended:1.7.8\")".into());
    }
    deps.push(format!("implementation(\"androidx.activity:activity-compose:{ACTIVITY_COMPOSE}\")"));
    // The lifecycle in composition (the runtime's TwinScreenLifecycle).
    deps.push(format!("implementation(\"androidx.lifecycle:lifecycle-runtime-compose:{LIFECYCLE}\")"));
    let abis: Vec<String> = options.abis.iter().map(|a| kotlin_str(a)).collect();
    write(&dir.join("build.gradle.kts"), format!(
        "{HEADER}\nplugins {{\n    id(\"com.android.application\")\n    id(\"org.jetbrains.kotlin.plugin.compose\")\n}}\n\n\
         android {{\n    namespace = {id}\n    compileSdk = {COMPILE_SDK}\n\n    defaultConfig {{\n        applicationId = {id}\n        minSdk = {min}\n        targetSdk = {TARGET_SDK}\n        \
         versionCode = {build}\n        versionName = {version}\n        ndk {{ abiFilters += listOf({abis}) }}\n{placeholders}    }}\n\n    signingConfigs {{\n        // Release signing from the environment; without it, the debug key.\n        \
         System.getenv(\"TWINUI_KEYSTORE\")?.let {{ keystore ->\n            create(\"release\") {{\n                storeFile = file(keystore)\n                \
         storePassword = System.getenv(\"TWINUI_KEYSTORE_PASSWORD\")\n                keyAlias = System.getenv(\"TWINUI_KEY_ALIAS\")\n                \
         keyPassword = System.getenv(\"TWINUI_KEY_PASSWORD\")\n            }}\n        }}\n    }}\n\n    buildTypes {{\n        release {{\n            \
         signingConfig = signingConfigs.findByName(\"release\") ?: signingConfigs.getByName(\"debug\")\n            isMinifyEnabled = true\n            isShrinkResources = true\n            \
         proguardFiles(getDefaultProguardFile(\"proguard-android-optimize.txt\"), \"proguard-rules.pro\")\n        }}\n        \
         // en-XA and ar-XB (accented, right to left) in Settings and adb, to check layouts.\n        debug {{\n            isPseudoLocalesEnabled = true\n        }}\n    }}\n\n    \
         buildFeatures {{\n        compose = true\n    }}\n}}\n\n\
         dependencies {{\n{deps}}}\n",
        id = kotlin_str(&app.id),
        min = app.min_sdk,
        build = app.build,
        version = kotlin_str(&app.version),
        abis = abis.join(", "),
        placeholders = placeholders.concat(),
        deps = deps.iter().map(|d| format!("    {d}\n")).collect::<String>(),
    ))
}

/// What Android is told about the app's languages: `locales_config.xml` (Settings › the app ›
/// Language and LocaleManager offer these; a release build its shipped languages, a debug build
/// every locale and the pseudo-locales), and the app's name in each, when it comes from the
/// catalog. Returns the manifest's `android:label`.
fn languages(project: &Project, dir: &Path) -> Result<String, String> {
    let app = &project.config.app;
    let main = dir.join("src/main/res");
    let generated = ["src/main/res", "src/debug/res", "src/release/res"].map(|d| dir.join(d));
    // What a catalog that's gone (or a language that's gone) left behind.
    for res in &generated {
        let _ = std::fs::remove_file(res.join("xml/locales_config.xml"));
        for entry in std::fs::read_dir(res).into_iter().flatten().flatten() {
            let strings = entry.path().join("twin_strings.xml");
            if strings.is_file() {
                let _ = std::fs::remove_file(strings);
            }
        }
    }
    let Some(catalog) = &project.catalog else { return Ok(xml(&project.words(&app.name, None)?)) };
    let config = |locales: &[String]| {
        let entries: String = locales.iter().map(|l| format!("    <locale android:name=\"{}\" />\n", xml(l))).collect();
        format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by twinui from twinui.toml [i18n]. Do not edit. -->\n<locale-config xmlns:android=\"http://schemas.android.com/apk/res/android\">\n{entries}</locale-config>\n")
    };
    let mut debug = project.locales(false);
    debug.extend(["en-XA".to_string(), "ar-XB".to_string()]);
    write(&dir.join("src/release/res/xml/locales_config.xml"), config(&project.locales(true)))?;
    write(&dir.join("src/debug/res/xml/locales_config.xml"), config(&debug))?;
    if matches!(app.name, crate::project::Words::Text(_)) {
        return Ok(xml(&project.words(&app.name, None)?));
    }
    let shipped = project.locales(true);
    for locale in project.locales(false) {
        let name = project.words(&app.name, Some(&locale))?;
        let qualifier = if locale == catalog.source {
            "values".to_string()
        } else if locale.contains(['-', '_']) {
            format!("values-b+{}", locale.replace(['-', '_'], "+"))
        } else {
            format!("values-{locale}")
        };
        // Languages a release doesn't ship are in the debug build only.
        let res = if shipped.contains(&locale) { main.clone() } else { dir.join("src/debug/res") };
        write(&res.join(qualifier).join("twin_strings.xml"), format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by twinui from the catalog. Do not edit. -->\n<resources>\n    <string name=\"twin_app_name\">{}</string>\n</resources>\n",
            android_string(&name)
        ))?;
    }
    Ok("@string/twin_app_name".into())
}

/// Text as an Android string resource: XML-escaped, and `'`, `"`, `@` and `?` escaped as aapt wants.
fn android_string(text: &str) -> String {
    let escaped = xml(&text.replace('\\', "\\\\").replace('\'', "\\'").replace('"', "\\\""));
    if escaped.starts_with(['@', '?']) { format!("\\{escaped}") } else { escaped }
}

fn library_module(namespace: &str, min_sdk: u32, compose: bool, deps: &[String]) -> String {
    let compose_plugin = if compose { "    id(\"org.jetbrains.kotlin.plugin.compose\")\n" } else { "" };
    let compose_feature = if compose { "\n    buildFeatures {\n        compose = true\n    }\n" } else { "" };
    format!(
        "{HEADER}\nplugins {{\n    id(\"com.android.library\")\n{compose_plugin}}}\n\n\
         android {{\n    namespace = {namespace}\n    compileSdk = {COMPILE_SDK}\n    defaultConfig {{\n        minSdk = {min_sdk}\n    }}\n{compose_feature}}}\n\n\
         dependencies {{\n{deps}}}\n",
        namespace = kotlin_str(namespace),
        deps = deps.iter().map(|d| format!("    {d}\n")).collect::<String>(),
    )
}

fn compose_dependencies() -> Vec<String> {
    vec![
        format!("implementation(platform(\"androidx.compose:compose-bom:{COMPOSE_BOM}\"))"),
        "implementation(\"androidx.compose.ui:ui\")".into(),
        "implementation(\"androidx.compose.foundation:foundation\")".into(),
        "implementation(\"androidx.compose.material3:material3\")".into(),
        // Icon("…"): Material's core icons (frozen at 1.7.8, outside the BOM).
        "implementation(\"androidx.compose.material:material-icons-core:1.7.8\")".into(),
    ]
}

const HEADER: &str = "// Generated by twinui from twinui.toml and the app's crates. Do not edit.\n";

fn utf8(path: &Path) -> Result<Utf8PathBuf, String> {
    Utf8PathBuf::from_path_buf(path.to_path_buf()).map_err(|p| format!("{}: not UTF-8", p.display()))
}

fn set_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("{}: {e}", path.display()))
}
