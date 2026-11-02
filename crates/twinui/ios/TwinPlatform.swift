// twinui runtime: what Rust can't ask the platform for itself (twinui::platform).

import UIKit

enum TwinPlatform {
    /// At launch, before any screen: the Documents directory, the locale and the appearance.
    @MainActor
    static func start() {
        let documents = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        platformStarted(dataDir: documents.path, locale: Locale.current.identifier(.bcp47), darkMode: dark, utcOffsetMinutes: offset, debuggable: debuggable)
        NotificationCenter.default.addObserver(forName: NSLocale.currentLocaleDidChangeNotification, object: nil, queue: .main) { _ in
            MainActor.assumeIsolated { changed() }
        }
    }

    /// The appearance changed (the generated root view watches colorScheme and calls this).
    @MainActor
    static func changed() {
        platformChanged(locale: Locale.current.identifier(.bcp47), darkMode: dark, utcOffsetMinutes: offset)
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
