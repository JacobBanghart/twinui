// twinui runtime: what Rust can't ask the platform for itself (twinui::platform).

import UIKit

enum TwinPlatform {
    /// At launch, before any screen: the Documents directory, the locale and the appearance.
    /// `backup` is twinui.toml's.
    @MainActor
    static func start(backup: Bool) {
        excludeFromBackup(!backup)
        datePlatform(platform: TwinDates())
        // twinui::task's results come back on the main queue.
        taskMainLoop(main: TwinMainLoop())
        let documents = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        platformStarted(dataDir: documents.path, locale: locale, darkMode: dark, utcOffsetMinutes: offset, debuggable: debuggable)
        // twinui::platform::app_version and app_build, from the installed bundle.
        let info = Bundle.main.infoDictionary ?? [:]
        platformApp(version: info["CFBundleShortVersionString"] as? String ?? "", build: info["CFBundleVersion"] as? String ?? "")
        TwinLanguage.install()
        // The locale, the time zone, and the UTC offset (daylight saving time starts or ends, or
        // the app comes back after a while) can all change while the app runs.
        let changes: [Notification.Name] = [
            NSLocale.currentLocaleDidChangeNotification, .NSSystemTimeZoneDidChange,
            UIApplication.significantTimeChangeNotification, UIApplication.willEnterForegroundNotification,
        ]
        for name in changes {
            NotificationCenter.default.addObserver(forName: name, object: nil, queue: .main) { _ in
                MainActor.assumeIsolated { changed() }
            }
        }
    }

    /// twinui::platform::on_first_frame: process start to the first screen's first frame (as
    /// Android's first draw of its content), not the background frame before it. The generated
    /// root calls it on the run loop's turn after that frame, once per scene; Rust keeps the first.
    @MainActor
    static func firstScreenDrawn() {
        platformFirstFrame(startupMs: Int64((Date().timeIntervalSince(processStart)) * 1000))
    }

    /// What an app keeps stays on the phone unless it says otherwise (docs/opinions.md): iOS backs
    /// these up to iCloud otherwise. The flag on a directory covers what's in it, whenever that's
    /// written. First thing at every launch, before anything is written: a restore can lose the
    /// flag, and an app that turns `backup` on needs it cleared.
    private static func excludeFromBackup(_ excluded: Bool) {
        let manager = FileManager.default
        for directory in [FileManager.SearchPathDirectory.documentDirectory, .applicationSupportDirectory] {
            guard var url = manager.urls(for: directory, in: .userDomainMask).first else { continue }
            do {
                // Application Support doesn't exist until something makes it.
                try manager.createDirectory(at: url, withIntermediateDirectories: true)
                var values = URLResourceValues()
                values.isExcludedFromBackup = excluded
                try url.setResourceValues(values)
            } catch {
                NSLog("twinui: the backup flag on %@: %@", url.path, error.localizedDescription)
            }
        }
    }

    /// When the process started (sysctl's kinfo_proc).
    private static var processStart: Date {
        var info = kinfo_proc()
        var size = MemoryLayout<kinfo_proc>.stride
        var name: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid()]
        guard sysctl(&name, 4, &info, &size, nil, 0) == 0 else { return Date() }
        // p_starttime is a C macro (for p_un.__p_starttime), which Swift doesn't import.
        let start = info.kp_proc.p_un.__p_starttime
        return Date(timeIntervalSince1970: TimeInterval(start.tv_sec) + TimeInterval(start.tv_usec) / 1_000_000)
    }

    /// The appearance changed (the generated root view watches colorScheme and calls this).
    @MainActor
    static func changed() {
        platformChanged(locale: locale, darkMode: dark, utcOffsetMinutes: offset)
    }

    /// The app's language (its per-app language, among the .lproj folders it has) with the
    /// phone's region: "es-US".
    private static var locale: String {
        let current = Locale.current
        guard let language = Bundle.main.preferredLocalizations.first, language != "Base" else { return current.identifier(.bcp47) }
        if language.contains("-") { return language }
        return current.region.map { "\(language)-\($0.identifier)" } ?? language
    }

    private static var debuggable: Bool {
        #if DEBUG
        true
        #else
        false
        #endif
    }

    private static var offset: Int32 { Int32(TimeZone.current.secondsFromGMT() / 60) }

    @MainActor
    private static var dark: Bool { UITraitCollection.current.userInterfaceStyle == .dark }
}

/// twinui::platform::format_date: the skeleton as a localized template, in the app's language and
/// the current time zone.
final class TwinDates: DatePlatform, @unchecked Sendable {
    func formatDate(epochMs: Int64, skeleton: String, locale: String) -> String {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: locale)
        formatter.setLocalizedDateFormatFromTemplate(skeleton)
        return formatter.string(from: Date(timeIntervalSince1970: Double(epochMs) / 1000))
    }
}

/// twinui::task::on_main: Rust has work queued for the main thread; run it on the main queue's
/// next turn (never inside an action), after a background start.
final class TwinMainLoop: MainLoop, @unchecked Sendable {
    func wake() {
        TwinStart.post { taskRunMain() }
    }
}
