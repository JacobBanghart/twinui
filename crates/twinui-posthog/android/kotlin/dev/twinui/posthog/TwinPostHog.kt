package dev.twinui.posthog

import android.app.Application
import com.posthog.PersonProfiles
import com.posthog.PostHog
import com.posthog.android.PostHogAndroid
import com.posthog.android.PostHogAndroidConfig
import org.json.JSONArray
import org.json.JSONObject
import uniffi.twinui_posthog.Config
import uniffi.twinui_posthog.PostHogPlatform
import uniffi.twinui_posthog.installPosthogPlatform

/** twinui-posthog on Android: posthog-android. */
object TwinPostHog {
    private lateinit var application: Application

    fun install(application: Application) {
        this.application = application
        installPosthogPlatform(Adapter)
    }

    private object Adapter : PostHogPlatform {
        override fun setup(config: Config) {
            val options = PostHogAndroidConfig(config.key, config.host).apply {
                captureApplicationLifecycleEvents = true
                // Screens come from the app (twinui_posthog::screen), by route.
                captureScreenViews = false
                preloadFeatureFlags = true
                personProfiles = PersonProfiles.IDENTIFIED_ONLY
                sessionReplay = config.sessionReplay
                sessionReplayConfig.maskAllTextInputs = true
                sessionReplayConfig.maskAllImages = true
                errorTrackingConfig.autoCapture = config.errorTracking
            }
            PostHogAndroid.setup(application, options)
        }

        override fun capture(event: String, propertiesJson: String) =
            PostHog.capture(event, properties = map(JSONObject(propertiesJson)))

        override fun screen(name: String, propertiesJson: String) =
            PostHog.screen(name, map(JSONObject(propertiesJson)))

        override fun identify(distinctId: String) = PostHog.identify(distinctId)
    }

    private fun map(json: JSONObject): Map<String, Any> = json.keys().asSequence().associateWith { value(json.get(it)) }

    private fun value(value: Any): Any = when (value) {
        is JSONObject -> map(value)
        is JSONArray -> (0 until value.length()).map { value(value.get(it)) }
        else -> value
    }
}
