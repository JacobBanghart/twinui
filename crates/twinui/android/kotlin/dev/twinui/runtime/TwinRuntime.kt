package dev.twinui.runtime

import android.app.Activity
import android.app.Application
import android.content.ComponentCallbacks
import android.content.Intent
import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat
import uniffi.twinui.Appearance
import java.lang.ref.WeakReference
import java.util.Locale
import uniffi.twinui.platformChanged
import uniffi.twinui.platformStarted

/**
 * What capabilities share in the app's process: the application, the activity in front (to
 * start activities and ask for permissions from), and the intents the app is opened with.
 * The generated application class installs it before any capability.
 */
object TwinRuntime {
    lateinit var application: Application
        private set

    private var front: WeakReference<Activity>? = null
    private val intentListeners = mutableListOf<(Intent) -> Unit>()

    /** The activity on screen, if any. */
    val activity: Activity? get() = front?.get()

    fun install(application: Application) {
        this.application = application
        // What Rust can't ask the platform for itself (twinui::platform), now and on every change.
        platformStarted(application.filesDir.absolutePath, locale(application.resources.configuration), dark(application.resources.configuration), offset(),
            application.applicationInfo.flags and android.content.pm.ApplicationInfo.FLAG_DEBUGGABLE != 0)
        appVersion(application)
        uniffi.twinui.datePlatform(Dates)
        // twinui::task's results come back on the main thread.
        uniffi.twinui.taskMainLoop(TwinMain)
        TwinLanguage.install(application)
        TwinDialogs.install()
        TwinAppearance.install()
        application.registerComponentCallbacks(object : ComponentCallbacks {
            override fun onConfigurationChanged(config: Configuration) {
                refresh(config)
            }

            @Deprecated("Deprecated in Java")
            override fun onLowMemory() {}
        })
        // A new time zone, or the clock set, while the app runs.
        val clock = object : android.content.BroadcastReceiver() {
            override fun onReceive(context: android.content.Context, intent: Intent) {
                refresh(application.resources.configuration)
            }
        }
        val changes = android.content.IntentFilter().apply {
            addAction(Intent.ACTION_TIMEZONE_CHANGED)
            addAction(Intent.ACTION_TIME_CHANGED)
        }
        if (android.os.Build.VERSION.SDK_INT >= 33) {
            application.registerReceiver(clock, changes, android.content.Context.RECEIVER_NOT_EXPORTED)
        } else {
            application.registerReceiver(clock, changes)
        }
        application.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
            override fun onActivityCreated(activity: Activity, state: Bundle?) {
                front = WeakReference(activity)
                reportFirstFrame(activity)
                // Only a fresh start: a recreated activity (rotation) has seen its intent already.
                if (state == null) activity.intent?.let(::deliver)
            }

            override fun onActivityResumed(activity: Activity) {
                front = WeakReference(activity)
                // The UTC offset moves with daylight saving time, and a process lives for days.
                refresh(activity.resources.configuration)
            }

            override fun onActivityDestroyed(activity: Activity) {
                if (front?.get() === activity) front = null
            }

            override fun onActivityStarted(activity: Activity) {}
            override fun onActivityPaused(activity: Activity) {}
            override fun onActivityStopped(activity: Activity) {}
            override fun onActivitySaveInstanceState(activity: Activity, state: Bundle) {}
        })
    }

    /** twinui::platform::app_version and app_build: the installed package's versionName and versionCode. */
    private fun appVersion(application: Application) {
        val info = application.packageManager.getPackageInfo(application.packageName, 0)
        @Suppress("DEPRECATION") // longVersionCode from API 28; versionCode holds it below.
        val build = if (Build.VERSION.SDK_INT >= 28) info.longVersionCode else info.versionCode.toLong()
        uniffi.twinui.platformApp(info.versionName.orEmpty(), build.toString())
    }

    private var firstFrameReported = false

    /** twinui::platform::on_first_frame: process start to the first frame drawn, once. */
    private fun reportFirstFrame(activity: Activity) {
        if (firstFrameReported) return
        firstFrameReported = true
        val view = activity.window.decorView
        view.viewTreeObserver.addOnDrawListener(object : android.view.ViewTreeObserver.OnDrawListener {
            var done = false
            override fun onDraw() {
                if (done) return
                done = true
                val startup = android.os.SystemClock.uptimeMillis() - android.os.Process.getStartUptimeMillis()
                // A draw listener can't be removed while drawing.
                view.post {
                    view.viewTreeObserver.removeOnDrawListener(this)
                    uniffi.twinui.platformFirstFrame(startup)
                }
            }
        })
    }

    private fun refresh(config: Configuration) = TwinStart.afterStart {
        platformChanged(locale(config), dark(config), offset())
    }

    /** The configuration's first locale: the per-app language where one is set (Android 13+). */
    private fun locale(config: Configuration): String =
        (if (config.locales.isEmpty) Locale.getDefault() else config.locales[0]).toLanguageTag()

    /** twinui::platform::format_date: ICU's skeletons, in the app's language and the phone's time zone now. */
    private object Dates : uniffi.twinui.DatePlatform {
        override fun formatDate(epochMs: Long, skeleton: String, locale: String): String =
            android.icu.text.DateFormat.getInstanceForSkeleton(skeleton, Locale.forLanguageTag(locale)).format(java.util.Date(epochMs))
    }

    /** Tells [listener] about every intent the app is opened with (a tapped notification, a link). */
    fun onIntent(listener: (Intent) -> Unit) {
        intentListeners += listener
    }

    private fun offset() = java.util.TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 60_000

    private fun dark(config: Configuration) =
        config.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES

    /** The generated activity forwards onNewIntent here. After the app's start, which links and taps go to. */
    fun deliver(intent: Intent) = TwinStart.afterStart {
        // A link the app was opened with (twinui.toml `links`) goes to twinui::platform::on_link.
        if (intent.action == Intent.ACTION_VIEW) intent.data?.let { uniffi.twinui.platformOpened(it.toString()) }
        intentListeners.forEach { it(intent) }
    }
}

/**
 * Material 3 in the app's theme.toml roles ([scheme], [typography]: the generated Tokens'), light
 * or dark as the app chose (twinui::appearance): the configuration below says so, so every
 * isSystemInDarkTheme() in the screens and the theme.toml colors follows it, and so do the bars.
 * Under the roles, Material's own colors, or with [dynamicColor] the wallpaper's (Android 12+).
 */
@Composable
fun TwinTheme(
    dynamicColor: Boolean = true,
    scheme: @Composable (ColorScheme) -> ColorScheme = { it },
    typography: @Composable (Typography) -> Typography = { it },
    content: @Composable () -> Unit,
) {
    val system = LocalConfiguration.current
    val appearance by TwinAppearance.chosen
    val config = when (appearance) {
        Appearance.SYSTEM -> system
        else -> Configuration(system).apply {
            val night = if (appearance == Appearance.DARK) Configuration.UI_MODE_NIGHT_YES else Configuration.UI_MODE_NIGHT_NO
            uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or night
        }
    }
    CompositionLocalProvider(LocalConfiguration provides config) {
        val dark = isSystemInDarkTheme()
        val context = LocalContext.current
        val base = when {
            dynamicColor && Build.VERSION.SDK_INT >= 31 && dark -> dynamicDarkColorScheme(context)
            dynamicColor && Build.VERSION.SDK_INT >= 31 -> dynamicLightColorScheme(context)
            dark -> darkColorScheme()
            else -> lightColorScheme()
        }
        val colors = scheme(base)
        // Dark icons on a light app, light ones on a dark app, whatever the system shows.
        val view = LocalView.current
        SideEffect {
            val window = (view.context as? Activity)?.window ?: return@SideEffect
            WindowCompat.getInsetsController(window, view).apply {
                isAppearanceLightStatusBars = !dark
                isAppearanceLightNavigationBars = !dark
            }
        }
        MaterialTheme(colorScheme = colors, typography = typography(Typography()), content = content)
    }
}
