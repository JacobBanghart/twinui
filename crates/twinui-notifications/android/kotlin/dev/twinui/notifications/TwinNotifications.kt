package dev.twinui.notifications

import android.Manifest
import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.os.Build
import androidx.core.app.ActivityCompat
import androidx.core.app.NotificationManagerCompat
import dev.twinui.runtime.TwinRuntime
import uniffi.twinui_notifications.Alert
import uniffi.twinui_notifications.Channel
import uniffi.twinui_notifications.Importance
import uniffi.twinui_notifications.NotificationsPlatform
import uniffi.twinui_notifications.Ongoing
import uniffi.twinui_notifications.installNotificationsPlatform
import uniffi.twinui_notifications.notificationOpened

/** twinui-notifications on Android. The generated application class installs it at startup. */
object TwinNotifications {
    private const val PERMISSION_REQUEST = 0x7417

    fun install(application: Application) {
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
        override fun enabled(): Boolean = NotificationManagerCompat.from(app).areNotificationsEnabled()

        override fun exactAlarms(): Boolean? = android.os.Build.VERSION.SDK_INT < 31 ||
            app.getSystemService(android.app.AlarmManager::class.java).canScheduleExactAlarms()

        override fun requestPermission() {
            // Asked for since Android 13, from an activity.
            if (Build.VERSION.SDK_INT < 33 || enabled()) return
            val activity = TwinRuntime.activity ?: return
            ActivityCompat.requestPermissions(activity, arrayOf(Manifest.permission.POST_NOTIFICATIONS), PERMISSION_REQUEST)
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
