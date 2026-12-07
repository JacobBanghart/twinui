package dev.twinui.haptics

import android.app.Application
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.VibrationEffect
import android.os.Vibrator
import android.view.HapticFeedbackConstants
import dev.twinui.runtime.TwinRuntime
import uniffi.twinui_haptics.Haptic
import uniffi.twinui_haptics.HapticsPlatform
import uniffi.twinui_haptics.installHapticsPlatform

/** twinui-haptics on Android: the vibrator for the warning and the alarm, the view's haptics for an error and a tap. */
object TwinHaptics {
    fun install(application: Application) {
        installHapticsPlatform(Adapter(application))
    }

    private class Adapter(private val application: Application) : HapticsPlatform {
        private val main = Handler(Looper.getMainLooper())

        override fun play(haptic: Haptic) {
            val vibrator = application.getSystemService(Vibrator::class.java)
            when (haptic) {
                Haptic.WARNING ->
                    if (Build.VERSION.SDK_INT >= 29) vibrator?.vibrate(VibrationEffect.createPredefined(VibrationEffect.EFFECT_DOUBLE_CLICK))
                    else vibrator?.pattern(longArrayOf(0, 30, 80, 30))
                Haptic.ALARM -> vibrator?.pattern(longArrayOf(0, 500, 200, 500))
                // A view's haptic, on the screen in front (none without one).
                Haptic.ERROR -> viewHaptic(if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.REJECT else HapticFeedbackConstants.LONG_PRESS)
                Haptic.TAP -> viewHaptic(HapticFeedbackConstants.CONTEXT_CLICK)
            }
        }

        /** A one-off waveform: timings in ms, off then on. Below Android 8 there's no VibrationEffect. */
        @Suppress("DEPRECATION")
        private fun Vibrator.pattern(timings: LongArray) {
            if (Build.VERSION.SDK_INT >= 26) vibrate(VibrationEffect.createWaveform(timings, -1)) else vibrate(timings, -1)
        }

        private fun viewHaptic(constant: Int) {
            main.post {
                val view = TwinRuntime.activity?.window?.decorView ?: return@post
                view.performHapticFeedback(constant)
            }
        }
    }
}
