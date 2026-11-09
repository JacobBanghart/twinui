//! The iOS app: an XcodeGen project generated under target/twinui/<app>/ios, never edited by
//! hand.
//!
//! - Sources/Bindings: UniFFI's Swift for every crate in the library; include/ has their C
//!   headers and one module map.
//! - Sources/<capability>: each capability's adapter, from the crate's ios/ directory.
//! - Sources/Screens and Sources/App.swift: the generated screens and app.
//! - PerfTests (with `--perf`): XCTest's launch and scrolling performance tests, a UI-test target
//!   in the app's scheme.
//!
//! Generating works anywhere; building needs macOS, Xcode and XcodeGen.

use std::path::{Path, PathBuf};

use camino::Utf8PathBuf;

use crate::project::Project;
use crate::util::{mirror, run, write, xml};

pub(crate) const DEPLOYMENT_TARGET: &str = "17.0";
pub(crate) const TARGETS: [&str; 2] = ["aarch64-apple-ios", "aarch64-apple-ios-sim"];

pub fn generate(project: &Project, perf: bool) -> Result<PathBuf, String> {
    project.check_natives("ios", "struct", twinui_dsl::swift::native_stubs)?;
    let pins = crate::pins::load(&project.config.sections)?;
    let bench = Bench::load(&project.config.sections)?;
    let signing = crate::ios_ship::Signing::load(&project.config.sections)?.settings();
    let out = project.out_dir("ios");
    let app = &project.config.app;
    let product = product_name(&project.package);

    run(&project.dir, "cargo", &["build", "-p", &project.package, "--lib"])?;
    bindings(project, &out)?;

    for capability in &project.capabilities {
        mirror(&capability.dir.join("ios"), &out.join("Sources").join(&capability.package))?;
    }
    // The app's own native views.
    mirror(&project.dir.join("ios"), &out.join("Sources/Native"))?;
    let screens = out.join("Sources/Screens");
    let mut files = Vec::new();
    for screen in &project.screens {
        let file = screens.join(format!("{}Screen.swift", screen.name));
        write(&file, twinui_dsl::swift::emit(screen))?;
        files.push(file);
    }
    let mut existing = Vec::new();
    if screens.is_dir() {
        crate::util::files(&screens, &mut existing).map_err(|e| format!("{}: {e}", screens.display()))?;
    }
    for stale in existing.iter().filter(|f| !files.contains(f)) {
        let _ = std::fs::remove_file(stale);
    }

    let tokens = screens.join("Tokens.swift");
    write(&tokens, twinui_dsl::theme::emit_swift(&project.theme))?;
    files.push(tokens);

    write(&out.join("Sources/App.swift"), app_swift(project))?;

    // The icon: one 1024 px image; Xcode makes the sizes.
    let icon_set = out.join("Sources/Assets.xcassets/AppIcon.appiconset");
    let has_icon = match project.icon() {
        Some(path) => {
            let png = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            write(&icon_set.join("icon.png"), png)?;
            write(&icon_set.join("Contents.json"), "{\n  \"images\" : [\n    {\n      \"filename\" : \"icon.png\",\n      \"idiom\" : \"universal\",\n      \
                \"platform\" : \"ios\",\n      \"size\" : \"1024x1024\"\n    }\n  ],\n  \"info\" : {\n    \"author\" : \"twinui\",\n    \"version\" : 1\n  }\n}\n")?;
            write(&out.join("Sources/Assets.xcassets/Contents.json"), "{\n  \"info\" : {\n    \"author\" : \"twinui\",\n    \"version\" : 1\n  }\n}\n")?;
            true
        }
        None => {
            let _ = std::fs::remove_dir_all(&icon_set);
            false
        }
    };
    // The screens' Image assets, as image sets named after them.
    let catalog = out.join("Sources/Assets.xcassets");
    let assets: Vec<_> = project.screens.iter().flat_map(|s| s.assets()).map(|a| (a.file, a.resource)).collect();
    let sets = image_assets(&assets, &project.dir.join("assets"), &catalog, &out.join("Sources/Images"))?;
    let launch_color = launch_color(project, &catalog)?;
    if has_icon || sets > 0 || launch_color {
        write(&catalog.join("Contents.json"), "{\n  \"info\" : {\n    \"author\" : \"twinui\",\n    \"version\" : 1\n  }\n}\n")?;
    }
    // XcodeGen sets AppIcon either way, which a catalog of images alone fails on.
    let icon_setting = if has_icon { "        ASSETCATALOG_COMPILER_APPICON_NAME: AppIcon\n" } else { "        ASSETCATALOG_COMPILER_APPICON_NAME: \"\"\n" };

    let entitlements: Vec<&String> = project.capabilities.iter().flat_map(|c| &c.meta.ios_entitlements).collect();
    if !entitlements.is_empty() {
        let keys: String = entitlements.iter().map(|k| format!("    <key>{}</key>\n    <true/>\n", xml(k))).collect();
        write(&out.join(format!("{product}.entitlements")), format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- {} -->\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\">\n<dict>\n{keys}</dict>\n</plist>\n",
            HEADER.trim_start_matches("// ").trim()
        ))?;
    }

    let mut frameworks = vec!["Metal".to_string(), "QuartzCore".to_string()];
    for framework in project.capabilities.iter().flat_map(|c| &c.meta.ios_frameworks) {
        if !frameworks.contains(framework) {
            frameworks.push(framework.clone());
        }
    }
    let ldflags: Vec<String> = std::iter::once(format!("'-l{}'", project.lib))
        .chain(frameworks.iter().flat_map(|f| ["'-framework'".to_string(), format!("'{f}'")]))
        .collect();
    let target_dir = project.target_dir.display();
    // What the capabilities ask the app's Info.plist for (usage descriptions), from twinui.toml.
    let mut info_settings = String::new();
    for capability in &project.capabilities {
        for (key, setting) in &capability.meta.ios_info {
            let value = project.setting(capability, setting, "iOS shows it when asking for the permission")?;
            info_settings.push_str(&format!("        INFOPLIST_KEY_{key}: \"{}\"\n", value.replace('\\', "\\\\").replace('"', "\\\"")));
        }
    }
    // What isn't a build setting goes in a partial Info.plist that Xcode merges into the one it
    // generates: the URL schemes the app opens (twinui.toml `links`), certificate pins
    // (`[[http.pins]]`: ATS's NSPinnedDomains, which URLSession enforces and twinui-http's
    // adapter reads back for the Rust client), and the languages it has (the catalog's shipped
    // ones).
    let mut info_keys = String::new();
    // The launch screen: the theme's `background`, which is the first frame's (App.swift), as
    // Android's splash; or the system's, which a generated one is.
    let (launch_keys, launch_setting) = launch_screen(launch_color);
    info_keys.push_str(&launch_keys);
    if !project.config.app.links.is_empty() {
        let schemes: String = project.config.app.links.iter().map(|s| format!("                <string>{}</string>\n", xml(s))).collect();
        info_keys.push_str(&format!(
            "    <key>CFBundleURLTypes</key>\n    <array>\n        <dict>\n            <key>CFBundleURLName</key>\n            <string>{}</string>\n            <key>CFBundleURLSchemes</key>\n            <array>\n{schemes}            </array>\n        </dict>\n    </array>\n",
            xml(&app.id),
        ));
    }
    if let Some(keys) = crate::pins::ios_keys(&pins) {
        info_keys.push_str(&keys);
    }
    let release_locales = project.locales(true);
    if !release_locales.is_empty() {
        let locales: String = release_locales.iter().map(|l| format!("        <string>{}</string>\n", xml(l))).collect();
        info_keys.push_str(&format!("    <key>CFBundleLocalizations</key>\n    <array>\n{locales}    </array>\n"));
    }
    let mut info_plist_setting = String::new();
    let _ = std::fs::remove_file(out.join("Links-Info.plist"));
    if info_keys.is_empty() {
        let _ = std::fs::remove_file(out.join("App-Info.plist"));
    } else {
        write(&out.join("App-Info.plist"), format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- {} -->\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\">\n<dict>\n{info_keys}</dict>\n</plist>\n",
            HEADER.trim_start_matches("// ").trim(),
        ))?;
        info_plist_setting.push_str("        INFOPLIST_FILE: App-Info.plist\n");
    }
    let (development_language, release_settings) = localizations(project, &out)?;
    let entitlements_setting = if entitlements.is_empty() {
        String::new()
    } else {
        format!("        CODE_SIGN_ENTITLEMENTS: {product}.entitlements\n")
    };
    // Swift packages the capabilities use, each linked to the app.
    let mut packages: Vec<&crate::project::SwiftPackage> = Vec::new();
    for package in project.capabilities.iter().flat_map(|c| &c.meta.ios_packages) {
        if !packages.iter().any(|p| p.name == package.name) {
            packages.push(package);
        }
    }
    let (packages_section, dependencies) = if packages.is_empty() {
        (String::new(), String::new())
    } else {
        (
            format!("packages:\n{}", packages.iter().map(|p| format!("  {}:\n    url: {}\n    from: \"{}\"\n", p.name, p.url, p.from)).collect::<String>()),
            format!("    dependencies:\n{}", packages.iter().map(|p| format!("      - package: {}\n", p.name)).collect::<String>()),
        )
    };
    let (scheme, perf_target) = perf_tests(&out, &product, &app.id, &bench, perf)?;
    write(&out.join("project.yml"), format!(
        "{HEADER}name: {product}\noptions:\n  bundleIdPrefix: {id}\n{development_language}  deploymentTarget:\n    iOS: \"{DEPLOYMENT_TARGET}\"\nsettings:\n  base:\n    SWIFT_VERSION: \"5.0\"\n{packages_section}\
         targets:\n  {product}:\n    type: application\n    platform: iOS\n    sources:\n      - path: Sources\n{dependencies}{scheme}    settings:\n      base:\n        \
         PRODUCT_BUNDLE_IDENTIFIER: {id}\n        MARKETING_VERSION: \"{version}\"\n        CURRENT_PROJECT_VERSION: \"{build}\"\n        GENERATE_INFOPLIST_FILE: YES\n        \
         INFOPLIST_KEY_CFBundleDisplayName: \"{name}\"\n{launch_setting}{icon_setting}{entitlements_setting}{signing}{info_settings}{info_plist_setting}        \
         SWIFT_INCLUDE_PATHS: ['$(inherited)', '$(SRCROOT)/include']\n        OTHER_LDFLAGS: [{ldflags}]\n        \
         LIBRARY_SEARCH_PATHS[sdk=iphoneos*]: ['$(inherited)', '{target_dir}/{device}/release']\n        \
         LIBRARY_SEARCH_PATHS[sdk=iphonesimulator*]: ['$(inherited)', '{target_dir}/{simulator}/release']\n        \
         EXCLUDED_ARCHS[sdk=iphonesimulator*]: x86_64\n{release_settings}{perf_target}",
        id = app.id,
        version = app.version,
        build = app.build,
        name = project.words(&app.name, None)?.replace('"', "\\\""),
        ldflags = ldflags.join(", "),
        device = TARGETS[0],
        simulator = TARGETS[1],
    ))?;
    eprintln!("twinui: iOS project in {}", out.display());
    Ok(out)
}

/// The app's entry point: the runtime, then each capability, then the app's `start`, before any
/// screen.
fn app_swift(project: &Project) -> String {
    let app = &project.config.app;
    let installs: String = project
        .capabilities
        .iter()
        .filter_map(|c| c.meta.ios_install.as_ref())
        .map(|install| format!("        {install}()\n"))
        .collect::<String>();
    // The app's start then the stack, before any screen; with `start-in-background`, the start on
    // a queue of its own (TwinStart), and the stack as the first screen comes, once it's done.
    let background_start = app.start.is_some() && app.start_in_background;
    // Each tab screen's tabs are known first, and with `restore-navigation` what the app left.
    let tabs: Vec<String> = project
        .screens
        .iter()
        .filter_map(|screen| {
            let tabs = screen.tabs.as_ref()?;
            let roots: Vec<String> = tabs.iter().map(|t| format!("\"{}\"", t.screen)).collect();
            Some(format!("\"{}\": [{}]", screen.name, roots.join(", ")))
        })
        .collect();
    let mut start_args = vec![format!("root: \"{}\"", app.root)];
    if !tabs.is_empty() {
        start_args.push(format!("tabs: [{}]", tabs.join(", ")));
    }
    // What the app left in the background (TwinNavigation.takeSaved), with `restore-navigation`.
    let restore = app.restore_navigation;
    if restore {
        start_args.push("saved: TwinNavigation.takeSaved()".into());
    }
    let navigation = format!("TwinNavigation.shared.start({})", start_args.join(", "));
    let installs = installs
        + &app.start.as_ref().map_or(String::new(), |f| {
            let call = format!("{}()", twinui_dsl::text::camel(f));
            if background_start { format!("        TwinStart.begin {{ {call} }}\n") } else { format!("        {call}\n") }
        })
        + &if background_start { String::new() } else { format!("        {navigation}\n") };
    // A link, and the first screen, after the start.
    let (open, appeared) = if background_start {
        (
            "url in TwinStart.afterStart { platformOpened(url: url.absoluteString) }".to_string(),
            format!("\n                    TwinStart.await()\n                    {navigation}\n                    started = true\n                "),
        )
    } else {
        ("platformOpened(url: $0.absoluteString)".to_string(), " started = true ".to_string())
    };
    // Every screen is a route; TwinNavRoot binds a NavigationStack to the Rust stack, and
    // TwinRoute shows a screen by its entry (a tab screen's tabs show theirs with it too).
    let routes: String = project
        .screens
        .iter()
        .map(|screen| format!("        case \"{0}\":\n            {0}Screen()\n", screen.name))
        .collect();
    let (phase, save) = if restore {
        (
            "    /// For twinui.toml `restore-navigation`: the navigation waits in a file while the app is in\n    \
             /// the background, for a launch after iOS ends it there.\n    @Environment(\\.scenePhase) private var scenePhase\n",
            "\n            .onChange(of: scenePhase) { _, phase in navigation.scene(phase) }",
        )
    } else {
        ("", "")
    };
    // The first frame's color: the theme's `background` (as Android's window), or the system's,
    // which is the generated launch screen's.
    let themed = project.theme.colors.contains_key("background");
    let background = if themed { "Tokens.background" } else { "Color(uiColor: .systemBackground)" };
    // Every screen on the theme's `background`, safe areas included, as Android's Surface under
    // its NavHost: on the stack's root and each pushed screen, a tab screen and each tab's. The
    // full frame centers what's smaller, as the hosting controller did. Without one, the
    // controllers' own systemBackground, which is the same color.
    let behind = if themed {
        "\n            // The theme's `background` behind the screen, safe areas included (Android's Surface).\n            \
         .frame(maxWidth: .infinity, maxHeight: .infinity)\n            .background(Tokens.background.ignoresSafeArea())"
    } else {
        ""
    };
    format!(
        "{SWIFT_HEADER}\nimport SwiftUI\n\n@main\nstruct TwinApp: App {{\n    init() {{\n        TwinPlatform.start(backup: {backup})\n        TwinDialogs.install()\n{installs}    }}\n\n    \
         var body: some Scene {{\n        WindowGroup {{\n            TwinNavRoot()\n                .tint(Tokens.Platform.tint)\n                .onOpenURL {{ {open} }}\n        }}\n    }}\n}}\n\n\
         /// The screen on top of the Rust navigation stack; a swipe back pops it. A tab screen on top\n\
         /// is shown alone: its tabs are NavigationStacks of their own.\nstruct TwinNavRoot: View {{\n    @State private var navigation = TwinNavigation.shared\n    \
         /// Off for the app's first frame, which is the background alone: iOS starts its launch\n    \
         /// transition (a fade from the launch screen) at an app's first frame, so the stack and the\n    \
         /// first screen are built while it runs rather than before it starts.\n    \
         @State private var started = false\n{phase}    \
         @Environment(\\.colorScheme) private var colorScheme\n\n    \
         var body: some View {{\n        if started {{\n            root{save}\n            \
         .onChange(of: colorScheme) {{ TwinPlatform.changed() }}\n            \
         // The run loop's next turn is after the first screen's first frame.\n            \
         .onAppear {{ DispatchQueue.main.async {{ TwinPlatform.firstScreenDrawn() }} }}\n        \
         }} else {{\n            {background}\n                .ignoresSafeArea()\n                \
         .onAppear {{ DispatchQueue.main.async {{{appeared}}} }}\n        }}\n    }}\n\n    \
         @ViewBuilder\n    private var root: some View {{\n        \
         if let top = navigation.state.stack.last, navigation.tabs(top) != nil {{\n            TwinRoute(key: top)\n        }} else {{\n            \
         NavigationStack(path: navigation.path) {{\n                TwinRoute(key: navigation.state.stack.first ?? \"{root}\")\n                    \
         .navigationDestination(for: String.self) {{ TwinRoute(key: $0).toolbar(.hidden, for: .navigationBar) }}\n                    \
         .toolbar(.hidden, for: .navigationBar)\n            }}\n        }}\n    }}\n}}\n\n\
         /// The screen of a navigation entry (`Contact#7`), told which entry it is.\nstruct TwinRoute: View {{\n    let key: String\n\n    \
         var body: some View {{\n        screen\n            .environment(\\.twinEntry, key){behind}\n    }}\n\n    \
         @ViewBuilder\n    private var screen: some View {{\n        \
         switch TwinNavigation.screen(key) {{\n{routes}        default:\n            Text(\"No screen named \\(key)\")\n        }}\n    }}\n}}\n",
        root = app.root,
        backup = app.backup,
    )
}

/// The app's languages for iOS: a `<locale>.lproj/InfoPlist.strings` per locale of the catalog,
/// with the app's name and the permission prompts in it (Settings › the app › Language offers
/// the languages with an .lproj, and the per-app language is read back through them). A
/// Release build leaves out the ones not shipped. Returns XcodeGen's `developmentLanguage` and
/// the Release settings.
fn localizations(project: &Project, out: &Path) -> Result<(String, String), String> {
    let sources = out.join("Sources");
    for entry in std::fs::read_dir(&sources).into_iter().flatten().flatten() {
        if entry.path().extension().is_some_and(|e| e == "lproj") {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
    let Some(catalog) = &project.catalog else { return Ok((String::new(), String::new())) };
    let strings = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
    for locale in project.locales(false) {
        let name = project.words(&project.config.app.name, Some(&locale))?;
        let mut lines = vec![format!("\"CFBundleDisplayName\" = \"{}\";", strings(&name)), format!("\"CFBundleName\" = \"{}\";", strings(&name))];
        for capability in &project.capabilities {
            for (key, setting) in &capability.meta.ios_info {
                let words = project.setting_words(capability, setting, "iOS shows it when asking for the permission")?;
                lines.push(format!("\"{key}\" = \"{}\";", strings(&project.words(&words, Some(&locale))?)));
            }
        }
        write(&sources.join(format!("{locale}.lproj/InfoPlist.strings")), format!("/* {} */\n{}\n", HEADER.trim_start_matches("# ").trim(), lines.join("\n")))?;
    }
    let shipped = project.locales(true);
    let unshipped: Vec<String> = project.locales(false).into_iter().filter(|l| !shipped.contains(l)).map(|l| format!("'*/{l}.lproj/*'")).collect();
    let release = if unshipped.is_empty() {
        String::new()
    } else {
        format!("      configs:\n        Release:\n          EXCLUDED_SOURCE_FILE_NAMES: [{}]\n", unshipped.join(", "))
    };
    Ok((format!("  developmentLanguage: {}\n", catalog.source), release))
}

/// The static libraries for device and simulator, the project, and a simulator build: Debug, or
/// with `release` the Release configuration; with `perf`, the app and its performance tests
/// (build-for-testing), which `xcodebuild test-without-building` then runs on a simulator.
pub fn build(project: &Project, release: bool, perf: bool) -> Result<PathBuf, String> {
    build_for(project, release, perf, &TARGETS)
}

/// [`build`], with the static libraries of `targets` only (`twinui run ios`: the simulator's).
pub(crate) fn build_for(project: &Project, release: bool, perf: bool, targets: &[&str]) -> Result<PathBuf, String> {
    let out = prepare(project, perf, targets)?;
    let product = product_name(&project.package);
    let args = xcodebuild_args(&product, release, perf);
    run(&out, "xcodebuild", &args.iter().map(String::as_str).collect::<Vec<_>>())?;
    if perf {
        let configuration = if release { "Release" } else { "Debug" };
        eprintln!(
            "twinui: performance tests built; run them on a simulator with\n  \
             xcodebuild test-without-building -project {} -scheme {product} -configuration {configuration} \
             -destination 'platform=iOS Simulator,id=<udid>' -resultBundlePath perf.xcresult\n\
             (TEST_RUNNER_TWINUI_PERF_ITERATIONS=<n> for other than 10 iterations a test)",
            out.join(format!("{product}.xcodeproj")).display()
        );
    }
    Ok(out)
}

/// The project and the static libraries of `targets`, then XcodeGen's .xcodeproj: what every
/// xcodebuild of the app starts from.
pub(crate) fn prepare(project: &Project, perf: bool, targets: &[&str]) -> Result<PathBuf, String> {
    if !cfg!(target_os = "macos") {
        return Err("building for iOS needs macOS (twinui generate ios works anywhere)".into());
    }
    let out = generate(project, perf)?;
    // The C in the app's crates (ring's, say) built for the app's oldest iOS, as Xcode builds the
    // Swift: without it, cc builds for the SDK's iOS, and the linker warns of each object.
    let deployment_target = format!("IPHONEOS_DEPLOYMENT_TARGET={DEPLOYMENT_TARGET}");
    for target in targets {
        run(&project.dir, "env", &[&deployment_target, "cargo", "rustc", "-p", &project.package, "--lib", "--release", "--target", target, "--crate-type", "staticlib"])?;
    }
    run(&out, "xcodegen", &["generate"])?;
    Ok(out)
}

fn xcodebuild_args(product: &str, release: bool, perf: bool) -> Vec<String> {
    let configuration = if release { "Release" } else { "Debug" };
    let project = format!("{product}.xcodeproj");
    let mut args = ["-project", &project, "-scheme", product, "-sdk", "iphonesimulator", "-configuration", configuration].map(str::to_owned).to_vec();
    if perf {
        args.extend(["-destination", "generic/platform=iOS Simulator", "build-for-testing"].map(str::to_owned));
    } else {
        args.push("build".to_owned());
    }
    args
}

/// The performance tests for `--perf`: their Swift, and for project.yml the app's scheme testing
/// with them and their UI-test target. Without `--perf`, none, and what an earlier one wrote goes.
fn perf_tests(out: &Path, product: &str, id: &str, bench: &Bench, perf: bool) -> Result<(String, String), String> {
    let dir = out.join("PerfTests");
    if !perf {
        let _ = std::fs::remove_dir_all(&dir);
        return Ok((String::new(), String::new()));
    }
    write(&dir.join("PerfTests.swift"), perf_tests_swift(bench))?;
    Ok((
        format!("    scheme:\n      testTargets: [{product}PerfTests]\n"),
        format!(
            "  {product}PerfTests:\n    type: bundle.ui-testing\n    platform: iOS\n    sources:\n      - path: PerfTests\n    dependencies:\n      - target: {product}\n    \
             settings:\n      base:\n        PRODUCT_BUNDLE_IDENTIFIER: {id}.perftests\n        GENERATE_INFOPLIST_FILE: YES\n        TEST_TARGET_NAME: {product}\n"
        ),
    ))
}

/// twinui.toml's `[bench]`: what the performance tests (and `twinui bench --scroll`) do beyond
/// launching the app.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Bench {
    /// The `id:`s the scroll test taps, in turn, from the root screen to reach the screen it
    /// scrolls (none: it scrolls the root screen).
    pub(crate) scroll_through: Vec<String>,
}

impl Bench {
    pub(crate) fn load(sections: &std::collections::BTreeMap<String, toml::Table>) -> Result<Bench, String> {
        let Some(section) = sections.get("bench") else { return Ok(Bench::default()) };
        let mut bench = Bench::default();
        for (key, value) in section {
            match (key.as_str(), value) {
                ("scroll-through", toml::Value::Array(ids)) => {
                    for id in ids {
                        let id = id.as_str().ok_or_else(|| format!("twinui.toml [bench] scroll-through: {id} isn't an id; write the ids as strings"))?;
                        bench.scroll_through.push(id.to_owned());
                    }
                }
                ("scroll-through", _) => return Err("twinui.toml [bench] scroll-through is a list of ids: scroll-through = [\"home-contacts\"]".into()),
                _ => return Err(format!("twinui.toml [bench] has no `{key}` (it has scroll-through)")),
            }
        }
        Ok(bench)
    }
}

/// The performance tests, measured by XCTest: cold launch until the first frame and until the app
/// responds (XCTApplicationLaunchMetric), and a fast swipe's scroll and deceleration on the screen
/// `[bench] scroll-through` reaches (XCTOSSignpostMetric's hitch time ratio and frame rate, on a
/// device).
fn perf_tests_swift(bench: &Bench) -> String {
    let swift_string = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let through = bench.scroll_through.iter().map(|id| swift_string(id)).collect::<Vec<_>>().join(", ");
    format!("{SWIFT_HEADER}{PERF_TESTS}").replace("[/* scroll-through */]", &format!("[{through}]"))
}

const PERF_TESTS: &str = include_str!("PerfTests.swift");

/// UniFFI's Swift and C headers for every crate, from the host build's metadata, sorted: what
/// `twinui generate` holds to [`swift_keywords`], for Android too (an Android-first app hears
/// before its first iOS build).
pub(crate) fn swift_bindings(project: &Project) -> Result<Vec<PathBuf>, String> {
    let generated = project.out_dir("bindings-swift");
    let _ = std::fs::remove_dir_all(&generated);
    uniffi::generate(uniffi::GenerateOptions {
        languages: vec![uniffi::TargetLanguage::Swift],
        source: utf8(&project.host_library())?,
        out_dir: utf8(&generated)?,
        config_override: None,
        format: false,
        crate_filter: None,
        metadata_no_deps: false,
    })
    .map_err(|e| format!("uniffi bindings: {e:#}"))?;

    let mut files = Vec::new();
    crate::util::files(&generated, &mut files).map_err(|e| format!("{}: {e}", generated.display()))?;
    files.sort();
    swift_keywords(&files)?;
    Ok(files)
}

/// A `#[uniffi::export(with_foreign)]` method named with a Swift keyword: UniFFI quotes it in the
/// trait's C vtable (`` `open` ``), which clang rejects, and only Xcode would say so (decision
/// M4 keeps the workaround: name it something else, as twinui-links' `open_url`).
fn swift_keywords(files: &[PathBuf]) -> Result<(), String> {
    let mut found = Vec::new();
    for file in files.iter().filter(|f| f.extension().is_some_and(|e| e == "h")) {
        let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        found.extend(header_keywords(&text));
    }
    if found.is_empty() {
        return Ok(());
    }
    Err(format!("a `with_foreign` method is named with a Swift keyword, which UniFFI's C header can't hold: {}; rename it", found.join(", ")))
}

/// What a header's code quotes, as `` `method` of Trait ``. (Its comments quote all sorts.)
fn header_keywords(header: &str) -> Vec<String> {
    let mut vtable = "";
    let mut found = Vec::new();
    for line in header.lines() {
        let code = line.split("//").next().unwrap_or_default();
        if let Some(name) = code.trim().strip_prefix("typedef struct UniffiVTableCallbackInterface") {
            vtable = name.trim_end_matches(['{', ' ']);
        }
        if let Some(quoted) = code.split('`').nth(1) {
            found.push(format!("`{quoted}` of {vtable}"));
        }
    }
    found
}

/// UniFFI's Swift for every crate, and one module map for all their C modules.
fn bindings(project: &Project, out: &Path) -> Result<(), String> {
    let files = swift_bindings(project)?;
    let swift = out.join("Sources/Bindings");
    let include = out.join("include");
    let mut wanted_swift = Vec::new();
    let mut module_map = String::new();
    for file in &files {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let content = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        match file.extension().and_then(|e| e.to_str()) {
            Some("swift") => {
                write(&swift.join(&name), &content)?;
                wanted_swift.push(swift.join(&name));
            }
            Some("h") => write(&include.join(&name), &content)?,
            // Clang reads one module.modulemap per directory; each crate declares its own module.
            Some("modulemap") => {
                module_map.push_str(String::from_utf8_lossy(&content).trim_end());
                module_map.push_str("\n\n");
            }
            _ => {}
        }
    }
    write(&include.join("module.modulemap"), module_map)?;
    duplicate_types(&wanted_swift)?;
    let mut existing = Vec::new();
    if swift.is_dir() {
        crate::util::files(&swift, &mut existing).map_err(|e| format!("{}: {e}", swift.display()))?;
    }
    for stale in existing.iter().filter(|f| !wanted_swift.contains(f)) {
        let _ = std::fs::remove_file(stale);
    }
    Ok(())
}

/// Every crate's bindings go into the one app module, where Kotlin keeps each in its own package
/// (`uniffi.<crate>`): two crates exporting the same type name (a screen's record and its core's
/// `MobilityOption`) build on Android and fail only in Xcode ("ambiguous for type lookup").
fn duplicate_types(files: &[PathBuf]) -> Result<(), String> {
    let mut seen: Vec<(String, String)> = Vec::new();
    let mut clashes = Vec::new();
    for file in files {
        let crate_name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        for line in text.lines() {
            let Some(rest) = ["public struct ", "public enum ", "public class ", "public protocol "].iter().find_map(|p| line.strip_prefix(p)) else { continue };
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            // UniFFI's FfiConverterType<Name> clashes along with <Name>: say it once.
            if name.is_empty() || name.starts_with("FfiConverter") {
                continue;
            }
            match seen.iter().find(|(n, _)| *n == name) {
                Some((_, other)) if *other != crate_name => clashes.push(format!("`{name}` ({other}.swift and {crate_name}.swift)")),
                Some(_) => {}
                None => seen.push((name, crate_name.clone())),
            }
        }
    }
    if clashes.is_empty() {
        return Ok(());
    }
    Err(format!(
        "two crates export the same type name, and on iOS every crate's bindings share the app's Swift module: {}; rename one",
        clashes.join(", ")
    ))
}

/// Image assets: a PNG or JPEG as an image set (`twin_asset_<stem>.imageset`, holding the file as
/// it is); a WebP, which an asset catalog drops ("not a valid extension"), as a file of the bundle
/// (`Images/twin_asset_<stem>.webp`, which the generated Swift loads with UIKit). Nothing an
/// earlier build left stays: the old file of an asset whose format changed (logo.png, now
/// logo.webp) or what's left of one removed. Returns how many image sets there are.
fn image_assets(assets: &[(String, String)], from: &Path, catalog: &Path, loose: &Path) -> Result<usize, String> {
    let mut sets = Vec::new();
    let mut files = Vec::new();
    for (file, resource) in assets {
        let path = from.join(file);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if file.to_ascii_lowercase().ends_with(".webp") {
            let shipped = loose.join(format!("{resource}.webp"));
            write(&shipped, bytes)?;
            files.push(shipped);
            continue;
        }
        let set = catalog.join(format!("{resource}.imageset"));
        write(&set.join(file), bytes)?;
        write(&set.join("Contents.json"), format!(
            "{{\n  \"images\" : [\n    {{\n      \"filename\" : \"{}\",\n      \"idiom\" : \"universal\"\n    }}\n  ],\n  \"info\" : {{\n    \"author\" : \"twinui\",\n    \"version\" : 1\n  }}\n}}\n",
            file
        ))?;
        for stale in std::fs::read_dir(&set).into_iter().flatten().flatten().map(|e| e.path()) {
            if stale.file_name().is_some_and(|n| n != "Contents.json" && n != file.as_str()) {
                std::fs::remove_file(&stale).map_err(|e| format!("{}: {e}", stale.display()))?;
            }
        }
        sets.push(set);
    }
    let ours = |p: &Path| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("twin_asset_"));
    for stale in std::fs::read_dir(catalog).into_iter().flatten().flatten().map(|e| e.path()) {
        if ours(&stale) && stale.extension().is_some_and(|e| e == "imageset") && !sets.contains(&stale) {
            std::fs::remove_dir_all(&stale).map_err(|e| format!("{}: {e}", stale.display()))?;
        }
    }
    for stale in std::fs::read_dir(loose).into_iter().flatten().flatten().map(|e| e.path()) {
        if ours(&stale) && !files.contains(&stale) {
            std::fs::remove_file(&stale).map_err(|e| format!("{}: {e}", stale.display()))?;
        }
    }
    Ok(sets.len())
}

/// The launch screen's color set in the asset catalog.
const LAUNCH_COLOR: &str = "TwinLaunchBackground";

/// The theme's `background`, light and dark, as the color set the launch screen names, in the
/// same sRGB values as `Tokens.background`; false (and no set) for a theme without one.
fn launch_color(project: &Project, catalog: &Path) -> Result<bool, String> {
    let set = catalog.join(format!("{LAUNCH_COLOR}.colorset"));
    let Some((light, dark)) = project.theme.colors.get("background") else {
        let _ = std::fs::remove_dir_all(&set);
        return Ok(false);
    };
    let color = |argb: u32, appearance: &str| {
        let channel = |shift: u32| format!("\"0x{:02X}\"", (argb >> shift) & 0xFF);
        format!(
            "    {{\n{appearance}      \"color\" : {{\n        \"color-space\" : \"srgb\",\n        \"components\" : {{\n          \"alpha\" : \"{:.3}\",\n          \
             \"blue\" : {},\n          \"green\" : {},\n          \"red\" : {}\n        }}\n      }},\n      \"idiom\" : \"universal\"\n    }}",
            f64::from((argb >> 24) & 0xFF) / 255.0,
            channel(0),
            channel(8),
            channel(16),
        )
    };
    let dark_appearance = "      \"appearances\" : [\n        {\n          \"appearance\" : \"luminosity\",\n          \"value\" : \"dark\"\n        }\n      ],\n";
    write(&set.join("Contents.json"), format!(
        "{{\n  \"colors\" : [\n{},\n{}\n  ],\n  \"info\" : {{\n    \"author\" : \"twinui\",\n    \"version\" : 1\n  }}\n}}\n",
        color(*light, ""),
        color(*dark, dark_appearance),
    ))?;
    Ok(true)
}

/// The launch screen: the color set's when there is one (keys for the partial Info.plist), else
/// the one Xcode generates (a build setting).
fn launch_screen(launch_color: bool) -> (String, &'static str) {
    match launch_color {
        true => (format!("    <key>UILaunchScreen</key>\n    <dict>\n        <key>UIColorName</key>\n        <string>{LAUNCH_COLOR}</string>\n    </dict>\n"), ""),
        false => (String::new(), "        INFOPLIST_KEY_UILaunchScreen_Generation: YES\n"),
    }
}

/// `notes` → `Notes`: the Xcode target and scheme.
pub(crate) fn product_name(package: &str) -> String {
    package
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map(|c| c.to_ascii_uppercase().to_string() + chars.as_str()).unwrap_or_default()
        })
        .collect()
}

const HEADER: &str = "# Generated by twinui from twinui.toml and the app's crates. Do not edit.\n";
const SWIFT_HEADER: &str = "// Generated by twinui from twinui.toml and the app's crates. Do not edit.\n";

fn utf8(path: &Path) -> Result<Utf8PathBuf, String> {
    Utf8PathBuf::from_path_buf(path.to_path_buf()).map_err(|p| format!("{}: not UTF-8", p.display()))
}

#[cfg(test)]
mod tests {
    use super::{app_swift, header_keywords, image_assets, launch_color, launch_screen, perf_tests, perf_tests_swift, xcodebuild_args, Bench};
    use crate::project::Project;
    use crate::util::write;

    /// A WebP asset ships as a file of the bundle, as it is (an asset catalog drops one), a PNG
    /// in its image set; what an earlier build left goes: the image set of the PNG the WebP was
    /// before, the set of an asset since removed, a WebP since removed. The app icon's set stays.
    #[test]
    fn a_webp_asset_ships_beside_the_catalog_and_nothing_old_stays() {
        let dir = std::env::temp_dir().join(format!("twinui-ios-image-assets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let webp = webp::Encoder::from_rgba(&[200, 100, 50, 255].repeat(16), 4, 4).encode(90.0).to_vec();
        write(&dir.join("assets/logo.webp"), &webp).unwrap();
        write(&dir.join("assets/badge.png"), "a png").unwrap();
        let (catalog, loose) = (dir.join("Assets.xcassets"), dir.join("Images"));
        for old in ["twin_asset_logo.imageset/logo.png", "twin_asset_gone.imageset/gone.png", "AppIcon.appiconset/icon.png", "twin_asset_badge.imageset/badge.jpg"] {
            write(&catalog.join(old), "stale").unwrap();
        }
        write(&loose.join("twin_asset_old.webp"), "stale").unwrap();
        let assets = [("logo.webp".to_string(), "twin_asset_logo".to_string()), ("badge.png".to_string(), "twin_asset_badge".to_string())];
        assert_eq!(image_assets(&assets, &dir.join("assets"), &catalog, &loose).unwrap(), 1);

        let names = |d: &std::path::Path| {
            let mut names: Vec<_> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            names.sort();
            names
        };
        assert_eq!(names(&loose), ["twin_asset_logo.webp"]);
        assert_eq!(std::fs::read(loose.join("twin_asset_logo.webp")).unwrap(), webp);
        assert_eq!(names(&catalog), ["AppIcon.appiconset", "twin_asset_badge.imageset"]);
        let set = catalog.join("twin_asset_badge.imageset");
        assert_eq!(names(&set), ["Contents.json", "badge.png"]);
        let contents = std::fs::read_to_string(set.join("Contents.json")).unwrap();
        assert!(contents.contains("\"filename\" : \"badge.png\""), "{contents}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The app's data stays off iCloud unless twinui.toml says otherwise, set before the
    /// capabilities and the app's `start` can write anything.
    #[test]
    fn backup_is_off_until_the_app_says_so() {
        let mut project = Project::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/notes")).unwrap();
        let app = app_swift(&project);
        let start = app.find("TwinPlatform.start(backup: false)\n").expect("off by default");
        assert!(start < app.find("start()\n").unwrap() && start < app.find("TwinNotifications.install()").unwrap(), "{app}");

        project.config.app.backup = true;
        assert!(app_swift(&project).contains("TwinPlatform.start(backup: true)\n"));
    }

    /// Tab screens' tabs are declared at the start, and `restore-navigation` reads what the app
    /// left in the background then and writes it as the scene goes there; without it, neither.
    #[test]
    fn the_start_knows_the_tabs_and_what_was_left() {
        let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let app = app_swift(&Project::load(&examples.join("navigation")).unwrap());
        assert!(app.contains("TwinNavigation.shared.start(root: \"Main\", tabs: [\"Main\": [\"Inbox\", \"People\", \"Settings\"]], saved: TwinNavigation.takeSaved())\n"), "{app}");
        assert!(app.contains(".onChange(of: scenePhase) { _, phase in navigation.scene(phase) }"), "{app}");
        assert!(app.contains("if let top = navigation.state.stack.last, navigation.tabs(top) != nil {"), "{app}");
        let notes = app_swift(&Project::load(&examples.join("notes")).unwrap());
        assert!(notes.contains("TwinNavigation.shared.start(root: \"Notes\")\n") && !notes.contains("scenePhase"), "{notes}");
    }

    /// The app's first frame is the background alone, in the theme's `background` or the
    /// system's: the stack and the first screen come on the next turn, under iOS's launch fade.
    /// on_first_frame waits for the first screen.
    #[test]
    fn the_first_frame_is_the_background() {
        let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let home = app_swift(&Project::load(&examples.join("nijii-home")).unwrap());
        let root = &home[home.find("struct TwinNavRoot").unwrap()..];
        let background = root.find("            Tokens.background\n                .ignoresSafeArea()\n").expect(&home);
        let stack = root.find("if started {\n            root\n").unwrap();
        assert!(stack < background && background < root.find("NavigationStack(path: navigation.path)").unwrap(), "{home}");
        assert!(root[background..].contains(".onAppear { DispatchQueue.main.async { started = true } }"), "{home}");
        assert!(root[stack..background].contains(".onAppear { DispatchQueue.main.async { TwinPlatform.firstScreenDrawn() } }"), "{home}");

        // feed's theme has no `background`.
        assert!(app_swift(&Project::load(&examples.join("feed")).unwrap()).contains("            Color(uiColor: .systemBackground)\n"));
    }

    /// Every screen sits on the theme's `background`, safe areas included, as Android's do on its
    /// Surface: TwinRoute shows the stack's root, each pushed screen, a tab screen and each tab's
    /// screens, so the background goes there once. A theme without one leaves the system's.
    #[test]
    fn every_screen_is_on_the_themes_background() {
        let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let gallery = app_swift(&Project::load(&examples.join("gallery")).unwrap());
        let route = &gallery[gallery.find("struct TwinRoute: View").expect(&gallery)..];
        let body = &route[..route.find("@ViewBuilder").unwrap()];
        assert!(
            body.contains("        screen\n            .environment(\\.twinEntry, key)\n            // The theme's `background` behind the screen, safe areas included (Android's Surface).\n            .frame(maxWidth: .infinity, maxHeight: .infinity)\n            .background(Tokens.background.ignoresSafeArea())\n    }"),
            "{body}"
        );
        // The stacks and the tabs (TwinTabs, through the tab screen's closure) show screens only
        // through TwinRoute.
        assert!(gallery.contains("TwinRoute(key: navigation.state.stack.first ?? \"Gallery\")"), "{gallery}");
        assert!(gallery.contains(".navigationDestination(for: String.self) { TwinRoute(key: $0)"), "{gallery}");
        assert!(gallery.contains("            TwinRoute(key: top)\n"), "{gallery}");

        let feed = app_swift(&Project::load(&examples.join("feed")).unwrap());
        assert!(!feed.contains("Tokens.background") && feed.contains("        screen\n            .environment(\\.twinEntry, key)\n    }"), "{feed}");
    }

    /// Each example's App.swift, held to tests/golden/<example>/App.swift: the root, the stack,
    /// the routes, the background. `TWINUI_BLESS=1` rewrites them; read the diff first.
    #[test]
    fn app_swift_is_golden() {
        let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut differ = Vec::new();
        for entry in std::fs::read_dir(here.join("../../examples")).unwrap().flatten() {
            if !entry.path().join("twinui.toml").is_file() {
                continue;
            }
            let generated = app_swift(&Project::load(&entry.path()).unwrap());
            let golden = here.join("tests/golden").join(entry.file_name()).join("App.swift");
            if std::env::var_os("TWINUI_BLESS").is_some() {
                std::fs::create_dir_all(golden.parent().unwrap()).unwrap();
                std::fs::write(&golden, &generated).unwrap();
            } else if std::fs::read_to_string(&golden).ok().as_deref() != Some(generated.as_str()) {
                differ.push(golden.display().to_string());
            }
        }
        assert!(differ.is_empty(), "App.swift differs from (TWINUI_BLESS=1 to accept, after reading the diff):\n{}", differ.join("\n"));
    }

    /// The launch screen is the theme's `background`, light and dark, in the values Tokens has,
    /// so it's the first frame's color; a theme without one keeps the system's, and a color set
    /// an earlier build left goes.
    #[test]
    fn the_launch_screen_is_the_themes_background() {
        let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let dir = std::env::temp_dir().join(format!("twinui-ios-launch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let catalog = dir.join("Assets.xcassets");
        assert!(launch_color(&Project::load(&examples.join("nijii-home")).unwrap(), &catalog).unwrap());
        let set = std::fs::read_to_string(catalog.join("TwinLaunchBackground.colorset/Contents.json")).unwrap();
        let components = |r: &str, g: &str, b: &str| format!("\"alpha\" : \"1.000\",\n          \"blue\" : \"{b}\",\n          \"green\" : \"{g}\",\n          \"red\" : \"{r}\"\n");
        let (light, dark) = (set.find(&components("0xFF", "0xFF", "0xFF")).expect(&set), set.find(&components("0x0A", "0x0A", "0x0A")).expect(&set));
        let appearance = set.find("\"appearance\" : \"luminosity\",\n          \"value\" : \"dark\"").expect(&set);
        assert!(light < appearance && appearance < dark, "{set}");
        assert!(set.contains("\"color-space\" : \"srgb\""), "{set}");
        assert_eq!(launch_screen(true), ("    <key>UILaunchScreen</key>\n    <dict>\n        <key>UIColorName</key>\n        <string>TwinLaunchBackground</string>\n    </dict>\n".to_string(), ""));

        // feed's theme has no `background`: the system's launch screen, as its first frame.
        assert!(!launch_color(&Project::load(&examples.join("feed")).unwrap(), &catalog).unwrap());
        assert!(!catalog.join("TwinLaunchBackground.colorset").exists());
        assert_eq!(launch_screen(false), (String::new(), "        INFOPLIST_KEY_UILaunchScreen_Generation: YES\n"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The app's start, then the stack, in the app's init; with `start-in-background`, the start
    /// on a queue of its own, and the first screen and links wait for it, after the background's
    /// first frame.
    #[test]
    fn the_start_runs_first_or_in_the_background() {
        let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let mut project = Project::load(&examples.join("notes")).unwrap();
        let app = app_swift(&project);
        assert!(app.contains("TwinNotifications.install()\n        start()\n        TwinNavigation.shared.start(root: \"Notes\")\n    }"), "{app}");
        assert!(app.contains(".onOpenURL { platformOpened(url: $0.absoluteString) }"), "{app}");
        assert!(app.contains(".onAppear { DispatchQueue.main.async { started = true } }"), "{app}");
        assert!(!app.contains("TwinStart"), "{app}");

        project.config.app.start_in_background = true;
        let app = app_swift(&project);
        assert!(app.contains("TwinNotifications.install()\n        TwinStart.begin { start() }\n    }"), "{app}");
        assert!(app.contains(".onOpenURL { url in TwinStart.afterStart { platformOpened(url: url.absoluteString) } }"), "{app}");
        assert!(app.contains(".onAppear { DispatchQueue.main.async {\n                    TwinStart.await()\n                    TwinNavigation.shared.start(root: \"Notes\")\n                    started = true\n                } }"), "{app}");
    }

    /// `twinui build ios --release` builds the Release configuration, not Debug.
    #[test]
    fn release_builds_the_release_configuration() {
        assert_eq!(xcodebuild_args("Notes", false, false).join(" "), "-project Notes.xcodeproj -scheme Notes -sdk iphonesimulator -configuration Debug build");
        assert_eq!(xcodebuild_args("Notes", true, false).join(" "), "-project Notes.xcodeproj -scheme Notes -sdk iphonesimulator -configuration Release build");
        // With the performance tests: the app and the tests, for any simulator.
        assert_eq!(
            xcodebuild_args("Notes", true, true).join(" "),
            "-project Notes.xcodeproj -scheme Notes -sdk iphonesimulator -configuration Release -destination generic/platform=iOS Simulator build-for-testing"
        );
    }

    /// `[bench] scroll-through` takes ids, and nothing else is in `[bench]`.
    #[test]
    fn bench_takes_the_ids_to_scroll_through() {
        let sections = |toml: &str| toml.parse::<toml::Table>().unwrap().into_iter().map(|(k, v)| (k, v.as_table().unwrap().clone())).collect();
        assert_eq!(Bench::load(&sections("[notifications]\nongoing-reason = \"x\"\n")), Ok(Bench::default()));
        assert_eq!(Bench::load(&sections("[bench]\nscroll-through = [\"home-contacts\", \"a\\\"b\"]\n")), Ok(Bench { scroll_through: vec!["home-contacts".into(), "a\"b".into()] }));
        assert!(Bench::load(&sections("[bench]\nscroll-through = \"home-contacts\"\n")).unwrap_err().contains("a list of ids"));
        assert!(Bench::load(&sections("[bench]\nscroll-through = [1]\n")).unwrap_err().contains("isn't an id"));
        assert!(Bench::load(&sections("[bench]\nscroll = [\"x\"]\n")).unwrap_err().contains("no `scroll`"));
    }

    /// `twinui generate ios --perf` adds the performance tests, with `[bench] scroll-through`, and
    /// a UI-test target in the app's scheme; without it, project.yml is as it was and the tests an
    /// earlier `--perf` wrote are gone.
    #[test]
    fn perf_adds_a_ui_test_target_and_takes_it_away() {
        let tests = perf_tests_swift(&Bench { scroll_through: vec!["home-contacts".into(), "say \"hi\"".into()] });
        assert!(tests.starts_with("// Generated by twinui"), "{tests}");
        assert!(tests.contains("static let scrollThrough: [String] = [\"home-contacts\", \"say \\\"hi\\\"\"]\n"), "{tests}");
        assert!(tests.contains("func testLaunch() {") && tests.contains("measure(metrics: [XCTApplicationLaunchMetric()], options: options)"), "{tests}");
        assert!(tests.contains("func testLaunchResponsive() {") && tests.contains("measure(metrics: [XCTApplicationLaunchMetric(waitUntilResponsive: true)], options: options)"), "{tests}");
        assert!(tests.contains("func testScroll() throws {") && tests.contains("XCTOSSignpostMetric.scrollingAndDecelerationMetric"), "{tests}");
        assert!(perf_tests_swift(&Bench::default()).contains("static let scrollThrough: [String] = []\n"));

        let out = std::env::temp_dir().join(format!("twinui-ios-perf-tests-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let bench = Bench { scroll_through: vec!["home-contacts".into()] };
        let (scheme, target) = perf_tests(&out, "Notes", "com.example.notes", &bench, true).unwrap();
        assert_eq!(std::fs::read_to_string(out.join("PerfTests/PerfTests.swift")).unwrap(), perf_tests_swift(&bench));
        assert_eq!(scheme, "    scheme:\n      testTargets: [NotesPerfTests]\n");
        assert_eq!(
            target,
            "  NotesPerfTests:\n    type: bundle.ui-testing\n    platform: iOS\n    sources:\n      - path: PerfTests\n    dependencies:\n      - target: Notes\n    \
             settings:\n      base:\n        PRODUCT_BUNDLE_IDENTIFIER: com.example.notes.perftests\n        GENERATE_INFOPLIST_FILE: YES\n        TEST_TARGET_NAME: Notes\n"
        );
        assert_eq!(perf_tests(&out, "Notes", "com.example.notes", &bench, false).unwrap(), (String::new(), String::new()));
        assert!(!out.join("PerfTests").exists() && out.is_dir());
        let _ = std::fs::remove_dir_all(&out);
    }

    /// A real header's lines around the `open` UniFFI writes, with what's in its comments.
    #[test]
    fn a_swift_keyword_in_a_vtable_is_found() {
        let header = "// This file was autogenerated by some hot garbage in the `uniffi` crate.\n\
            typedef struct UniffiVTableCallbackInterfaceLinksPlatform {\n\
            UniffiCallbackInterfaceFree _Nonnull uniffiFree;\n\
            UniffiCallbackInterfaceLinksPlatformMethod0 _Nonnull `open`;\n\
            UniffiCallbackInterfaceLinksPlatformMethod1 _Nonnull composeText;\n\
            } UniffiVTableCallbackInterfaceLinksPlatform;\n";
        assert_eq!(header_keywords(header), ["`open` of LinksPlatform"]);
        assert!(header_keywords("typedef struct UniffiVTableCallbackInterfaceX {\n    Method0 _Nonnull openUrl; // not `this`\n").is_empty());
    }
}
