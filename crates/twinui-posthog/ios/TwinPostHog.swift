// twinui-posthog on iOS: posthog-ios.

import Foundation
import PostHog

final class TwinPostHog: PostHogPlatform, @unchecked Sendable {
    static func install() {
        installPosthogPlatform(platform: TwinPostHog())
    }

    func setup(config: Config) {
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
        PostHogSDK.shared.capture(event, properties: Self.properties(propertiesJson))
    }

    func screen(name: String, propertiesJson: String) {
        PostHogSDK.shared.screen(name, properties: Self.properties(propertiesJson))
    }

    func identify(distinctId: String) {
        PostHogSDK.shared.identify(distinctId)
    }

    private static func properties(_ json: String) -> [String: Any] {
        (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any] ?? [:]
    }
}
