import UIKit
import UserNotifications

/// twinui-notifications on iOS. The notification center keeps scheduled alerts itself, across
/// restarts, so there's nothing to persist or re-arm. There's no ongoing notification without
/// Live Activities: show_ongoing returns false.
enum TwinNotifications {
    private static let adapter = Adapter()

    static func install() {
        UNUserNotificationCenter.current().delegate = adapter
        adapter.refresh()
        // The user may change it in Settings while the app is in the background.
        NotificationCenter.default.addObserver(forName: UIApplication.didBecomeActiveNotification, object: nil, queue: .main) { _ in
            adapter.refresh()
        }
        installNotificationsPlatform(platform: adapter)
    }

    private final class Adapter: NSObject, NotificationsPlatform, UNUserNotificationCenterDelegate, @unchecked Sendable {
        private let center = UNUserNotificationCenter.current()
        /// The center's last answer: enabled() is synchronous and the center isn't.
        private var authorized = false
        /// What's been scheduled since the last cancelAll: its removal, which runs once the center
        /// has listed what's pending, leaves these alone.
        private var scheduled = Set<String>()
        private let lock = NSLock()

        func refresh() {
            center.getNotificationSettings { settings in
                let allowed = [.authorized, .provisional, .ephemeral].contains(settings.authorizationStatus)
                DispatchQueue.main.async { self.authorized = allowed }
            }
        }

        func enabled() -> Bool {
            authorized
        }

        /// iOS has no exact-alarm setting.
        func exactAlarms() -> Bool? {
            nil
        }

        func openExactAlarmSettings() -> Bool {
            false
        }

        func requestPermission() {
            center.requestAuthorization(options: [.alert, .sound, .badge]) { granted, _ in
                DispatchQueue.main.async {
                    self.authorized = granted
                    notificationsPermissionAnswered(granted: granted)
                }
            }
        }

        /// iOS has no channels: sound and banners are per notification and per the user's settings.
        func createChannel(channel _: Channel) {}

        func schedule(alert: Alert) {
            let content = UNMutableNotificationContent()
            content.title = alert.title
            content.body = alert.body
            content.sound = .default
            content.userInfo = [Self.idKey: NSNumber(value: alert.id)]
            // Breaks through Focus; needs the time-sensitive entitlement, which the CLI adds.
            if alert.timeSensitive { content.interruptionLevel = .timeSensitive }
            let seconds = max(1, Double(alert.atMs) / 1000 - Date().timeIntervalSince1970)
            let trigger = UNTimeIntervalNotificationTrigger(timeInterval: seconds, repeats: false)
            let identifier = Self.identifier(alert.id)
            lock.lock()
            scheduled.insert(identifier)
            lock.unlock()
            center.add(UNNotificationRequest(identifier: identifier, content: content, trigger: trigger))
        }

        func cancel(id: UInt32) {
            center.removePendingNotificationRequests(withIdentifiers: [Self.identifier(id)])
            center.removeDeliveredNotifications(withIdentifiers: [Self.identifier(id)])
        }

        func cancelAll() {
            lock.lock()
            scheduled.removeAll()
            lock.unlock()
            center.getPendingNotificationRequests { requests in
                self.lock.lock()
                let since = self.scheduled
                self.lock.unlock()
                let ours = requests.map(\.identifier).filter { $0.hasPrefix(Self.prefix) && !since.contains($0) }
                self.center.removePendingNotificationRequests(withIdentifiers: ours)
            }
            center.getDeliveredNotifications { delivered in
                let ours = delivered.map(\.request.identifier).filter { $0.hasPrefix(Self.prefix) }
                self.center.removeDeliveredNotifications(withIdentifiers: ours)
            }
        }

        func showOngoing(ongoing _: Ongoing) -> Bool {
            false
        }

        func hideOngoing() {}

        // The completion handlers, not the `async` forms: this class isn't on the main actor, so
        // an `async` one returns on another thread, and UIKit finishes a tapped notification's
        // response there: "Call must be made on main thread", and the app is gone. The center
        // calls these on the main thread.

        /// Shown while the app is open too, as on Android.
        func userNotificationCenter(_: UNUserNotificationCenter, willPresent _: UNNotification,
                                    withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void) {
            completionHandler([.banner, .list, .sound])
        }

        func userNotificationCenter(_: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
                                    withCompletionHandler completionHandler: @escaping () -> Void) {
            if let id = response.notification.request.content.userInfo[Self.idKey] as? NSNumber {
                // After the app's start, which registers what a tap opens.
                let id = id.uint32Value
                MainActor.assumeIsolated { TwinStart.afterStart { notificationOpened(id: id) } }
            }
            completionHandler()
        }

        private static let prefix = "twinui.alert."
        private static let idKey = "twinui.alert"

        private static func identifier(_ id: UInt32) -> String {
            "\(prefix)\(id)"
        }
    }
}
