import Foundation
import SwiftUI

/// The screens' `#[saved]` fields (twinui::saved) while the app is in the background: written as
/// the scene goes to the background, removed as it's active again, so at a launch they're there
/// only when iOS ended the app in the background. Given back before the first screen.
enum TwinSaved {
    private static var file: URL {
        FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0].appendingPathComponent("twinui-saved.txt")
    }

    /// At launch, after the app's start and before the navigation: the fields the app left.
    static func restore() {
        defer { try? FileManager.default.removeItem(at: file) }
        if let saved = try? String(contentsOf: file, encoding: .utf8) {
            savedRestore(saved: saved)
        }
    }

    /// The scene's phase.
    static func scene(_ phase: ScenePhase) {
        switch phase {
        case .background:
            let saved = savedState()
            if saved.isEmpty { try? FileManager.default.removeItem(at: file) } else { try? saved.write(to: file, atomically: true, encoding: .utf8) }
        case .active: try? FileManager.default.removeItem(at: file)
        default: break
        }
    }
}
