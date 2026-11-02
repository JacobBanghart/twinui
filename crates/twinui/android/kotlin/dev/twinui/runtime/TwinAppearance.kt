package dev.twinui.runtime

import android.app.UiModeManager
import android.content.Context
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.mutableStateOf
import uniffi.twinui.Appearance
import uniffi.twinui.AppearancePlatform
import uniffi.twinui.appearancePlatform

/**
 * twinui::appearance on Android. [TwinTheme] reads [chosen] for the app's own screens; on Android
 * 12 and up the app's night mode is set as well, so the platform's dialogs, other libraries'
 * activities (the photo cropper) and the system bars follow it too.
 */
object TwinAppearance {
    val chosen = mutableStateOf(Appearance.SYSTEM)
    private val main = Handler(Looper.getMainLooper())

    fun install() {
        appearancePlatform(Adapter)
    }

    private object Adapter : AppearancePlatform {
        override fun apply(appearance: Appearance) {
            main.post {
                chosen.value = appearance
                if (Build.VERSION.SDK_INT >= 31) {
                    val modes = TwinRuntime.application.getSystemService(Context.UI_MODE_SERVICE) as UiModeManager
                    modes.setApplicationNightMode(
                        when (appearance) {
                            Appearance.LIGHT -> UiModeManager.MODE_NIGHT_NO
                            Appearance.DARK -> UiModeManager.MODE_NIGHT_YES
                            Appearance.SYSTEM -> UiModeManager.MODE_NIGHT_AUTO
                        },
                    )
                }
            }
        }
    }
}
