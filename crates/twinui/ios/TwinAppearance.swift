// twinui runtime: twinui::appearance on iOS, the windows' overrideUserInterfaceStyle. The
// theme.toml colors are dynamic UIColors, so they, SwiftUI's colorScheme and the system's sheets
// all follow it.

import UIKit

final class TwinAppearance: AppearancePlatform, @unchecked Sendable {
    static let shared = TwinAppearance()
    private var style = UIUserInterfaceStyle.unspecified

    @MainActor
    static func install() {
        // A window that shows up later (the app's first, made after this runs) gets it too.
        NotificationCenter.default.addObserver(forName: UIWindow.didBecomeVisibleNotification, object: nil, queue: .main) { note in
            (note.object as? UIWindow)?.overrideUserInterfaceStyle = shared.style
        }
        appearancePlatform(platform: shared)
    }

    func apply(appearance: Appearance) {
        DispatchQueue.main.async {
            self.style = switch appearance {
            case .light: .light
            case .dark: .dark
            case .system: .unspecified
            }
            let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            for window in scenes.flatMap(\.windows) {
                window.overrideUserInterfaceStyle = self.style
            }
        }
    }
}
