package dev.twinui.notifications

import android.Manifest
import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.app.NotificationManagerCompat
import dev.twinui.runtime.TwinResult
import dev.twinui.runtime.TwinRuntime
import uniffi.twinui_notifications.Alert
import uniffi.twinui_notifications.Channel
import uniffi.twinui_notifications.Importance
import uniffi.twinui_notifications.NotificationsPlatform
import uniffi.twinui_notifications.Ongoing
import uniffi.twinui_notifications.installNotificationsPlatform
import uniffi.twinui_notifications.notificationOpened
import uniffi.twinui_notifications.notificationsPermissionAnswered

/** twinui-notifications on Android. The generated application class installs it at startup. */
object TwinNotifications {
    private lateinit var permission: TwinResult<String, Boolean>

    fun install(application: Application) {
        permission = TwinResult(application, "twinui-notifications-permission", ActivityResultContracts.RequestPermission()) { _, granted ->
            notificationsPermissionAnswered(granted)
        }
        installNotificationsPlatform(Adapter(application))
        TwinRuntime.onIntent { intent ->
            val id = intent.getIntExtra(Alerts.EXTRA_OPENED, -1)
            if (id >= 0) {
                intent.removeExtra(Alerts.EXTRA_OPENED)
                notificationOpened(id.toUInt())
            }
        }
        // A new process (killed, restarted, woken by an alarm) has lost the timers: set them
        // again, and post what came due meanwhile. Re-setting an alarm replaces it.
        Alerts.rearm(application)
    }

    private class Adapter(private val app: Application) : NotificationsPlatform {
        private val main = android.os.Handler(android.os.Looper.getMainLooper())

        override fun enabled(): Boolean = NotificationManagerCompat.from(app).areNotificationsEnabled()

        override fun exactAlarms(): Boolean? = Alerts.canScheduleExact(app)

        override fun openExactAlarmSettings(): Boolean {
            if (Build.VERSION.SDK_INT < 31 || Alerts.canScheduleExact(app)) return false
            val page = Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.fromParts("package", app.packageName, null))
            val activity = TwinRuntime.activity ?: return false
            return try {
                activity.startActivity(page)
                true
            } catch (e: ActivityNotFoundException) {
                false // A build of Android without that page.
            }
        }

        override fun requestPermission() {
            // Asked for since Android 13, from an activity.
            main.post {
                if (Build.VERSION.SDK_INT < 33 || enabled() || !permission.launch(Manifest.permission.POST_NOTIFICATIONS)) {
                    notificationsPermissionAnswered(enabled())
                }
            }
        }

        override fun createChannel(channel: Channel) {
            if (Build.VERSION.SDK_INT < 26) return
            val importance = when (channel.importance) {
                Importance.LOW -> NotificationManager.IMPORTANCE_LOW
                Importance.DEFAULT -> NotificationManager.IMPORTANCE_DEFAULT
                Importance.HIGH -> NotificationManager.IMPORTANCE_HIGH
            }
            val created = NotificationChannel(channel.id, channel.name, importance).apply {
                // From Android 8 the channel, not the notification, decides how it vibrates.
                if (channel.vibrationMs.isNotEmpty()) {
                    enableVibration(true)
                    vibrationPattern = channel.vibrationMs.toLongArray()
                }
                if (importance == NotificationManager.IMPORTANCE_LOW) setSound(null, null)
            }
            app.getSystemService(NotificationManager::class.java).createNotificationChannel(created)
        }

        override fun schedule(alert: Alert) = Alerts.schedule(app, StoredAlert.from(alert))

        override fun cancel(id: UInt) = Alerts.cancel(app, id.toInt())

        override fun cancelAll() = Alerts.cancelAll(app)

        override fun showOngoing(ongoing: Ongoing): Boolean = OngoingService.show(app, StoredOngoing.from(ongoing))

        override fun hideOngoing() = OngoingService.hide(app)
    }
}
