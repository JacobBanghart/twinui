// twinui-posthog on iOS: posthog-ios.

import Foundation
import PostHog

final class TwinPostHog: PostHogPlatform, @unchecked Sendable {
    private let lock = NSLock()
    /// A setup posted to the main thread hasn't run yet: what's asked meanwhile waits behind it.
    private var settingUp = false

    static func install() {
        installPosthogPlatform(platform: TwinPostHog())
    }

    // PostHog sets up on the main thread, where its integrations watch the app's windows. Asked
    // from another (the app's start in the background), the setup is posted.
    func setup(config: Config) {
        if Thread.isMainThread { return Self.setUp(config) }
        lock.withLock { settingUp = true }
        TwinStart.post {
            Self.setUp(config)
            self.lock.withLock { self.settingUp = false }
        }
    }

    private static func setUp(_ config: Config) {
        let options = PostHogConfig(projectToken: config.key, host: config.host)
        options.captureApplicationLifecycleEvents = true
        // Screens come from the app (twinui_posthog::screen), by route.
        options.captureScreenViews = false
        options.preloadFeatureFlags = true
        options.personProfiles = .identifiedOnly
        options.sessionReplay = config.sessionReplay
        options.sessionReplayConfig.maskAllTextInputs = true
        options.sessionReplayConfig.maskAllImages = true
        options.errorTrackingConfig.autoCapture = config.errorTracking
        PostHogSDK.shared.setup(options)
    }

    func capture(event: String, propertiesJson: String) {
        afterSetup { PostHogSDK.shared.capture(event, properties: Self.properties(propertiesJson)) }
    }

    func screen(name: String, propertiesJson: String) {
        afterSetup { PostHogSDK.shared.screen(name, properties: Self.properties(propertiesJson)) }
    }

    func identify(distinctId: String) {
        afterSetup { PostHogSDK.shared.identify(distinctId) }
    }

    func flush() {
        afterSetup { PostHogSDK.shared.flush() }
    }

    func reset() {
        afterSetup { PostHogSDK.shared.reset() }
    }

    private func afterSetup(_ call: @escaping @Sendable () -> Void) {
        if lock.withLock({ settingUp }) { TwinStart.post(call) } else { call() }
    }

    private static func properties(_ json: String) -> [String: Any] {
        (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any] ?? [:]
    }
}
