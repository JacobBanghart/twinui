package dev.twinui.apps

import android.app.Application
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.util.Log
import uniffi.twinui_apps.AppsError
import uniffi.twinui_apps.AppsPlatform
import uniffi.twinui_apps.InstalledApp
import uniffi.twinui_apps.installAppsPlatform

/** twinui-apps on Android: PackageManager queries, and activity starts in a new task. */
object TwinApps {
    private const val TAG = "twinui-apps"
    private lateinit var app: Application

    fun install(application: Application) {
        app = application
        installAppsPlatform(Adapter)
    }

    private object Adapter : AppsPlatform {
        private val pm: PackageManager get() = app.packageManager

        override fun installed(packageName: String): InstalledApp? = try {
            val info = pm.getApplicationInfo(packageName, 0)
            InstalledApp(packageName, pm.getApplicationLabel(info).toString())
        } catch (e: PackageManager.NameNotFoundException) {
            null
        }

        override fun launcherApps(): List<InstalledApp> {
            val launcher = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
            return pm.queryIntentActivities(launcher, 0)
                .map { it.activityInfo.packageName }
                .distinct()
                .mapNotNull(::installed)
                .sortedBy { it.label.lowercase() }
        }

        override fun launch(packageName: String): AppsError? {
            val intent = pm.getLaunchIntentForPackage(packageName) ?: return AppsError.NotFound
            return start(intent)
        }

        override fun view(url: String, packageName: String?): AppsError? {
            val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url))
            packageName?.let { intent.setPackage(it) }
            return start(intent)
        }

        private fun start(intent: Intent): AppsError? = try {
            app.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            null
        } catch (e: ActivityNotFoundException) {
            AppsError.NotFound
        } catch (e: SecurityException) {
            Log.w(TAG, "start refused: $e")
            AppsError.Denied
        } catch (e: RuntimeException) {
            AppsError.Failed(e.toString())
        }
    }
}
