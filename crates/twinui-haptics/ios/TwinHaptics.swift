import AudioToolbox
import UIKit

/// twinui-haptics on iOS: the notification feedback generator, a light impact for a tap, and the long vibration for an alarm.
enum TwinHaptics {
    static func install() {
        installHapticsPlatform(platform: Adapter())
    }

    private final class Adapter: HapticsPlatform, @unchecked Sendable {
        func play(haptic: Haptic) {
            DispatchQueue.main.async {
                switch haptic {
                case .tap:
                    UIImpactFeedbackGenerator(style: .light).impactOccurred()
                case .warning:
                    UINotificationFeedbackGenerator().notificationOccurred(.warning)
                case .error:
                    UINotificationFeedbackGenerator().notificationOccurred(.error)
                case .alarm:
                    UINotificationFeedbackGenerator().notificationOccurred(.error)
                    AudioServicesPlaySystemSound(kSystemSoundID_Vibrate)
                }
            }
        }
    }
}
