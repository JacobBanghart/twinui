package dev.twinui.notifications

import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import dev.twinui.runtime.TwinStart
import org.json.JSONObject
import uniffi.twinui_notifications.Ongoing

private const val TAG = "twinui"

internal data class StoredOngoing(
    val channel: String,
    val title: String,
    val body: String,
    val endsAtMs: Long?,
    val endedTitle: String,
    val endedBody: String,
) {
    fun toJson(): String = JSONObject()
        .put("channel", channel).put("title", title).put("body", body)
        .put("endsAtMs", endsAtMs ?: -1L).put("endedTitle", endedTitle).put("endedBody", endedBody)
        .toString()

    companion object {
        fun from(o: Ongoing) = StoredOngoing(o.channel, o.title, o.body, o.endsAtMs, o.endedTitle, o.endedBody)

        fun parse(json: String): StoredOngoing? = runCatching {
            val o = JSONObject(json)
            StoredOngoing(
                o.getString("channel"), o.getString("title"), o.getString("body"),
                o.getLong("endsAtMs").takeIf { it >= 0 }, o.getString("endedTitle"), o.getString("endedBody"),
            )
        }.getOrNull()
    }
}

/**
 * The ongoing notification, as a foreground service: shown on the lock screen and in the
 * shade, counting down to its end, then switching to its ended texts. Keeping the process in
 * the foreground is also what makes the alerts' wake lock hold in Doze.
 *
 * Type specialUse: the app's reason (twinui.toml [notifications] ongoing-reason) goes in the
 * manifest. It has no time limit, may start from BOOT_COMPLETED, and comes back with the same
 * notification when its process is killed (START_REDELIVER_INTENT).
 */
class OngoingService : Service() {
    private val handler = Handler(Looper.getMainLooper())

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val ongoing = intent?.getStringExtra(EXTRA_ONGOING)?.let(StoredOngoing::parse)
        val stop = intent?.action == ACTION_STOP || ongoing == null
        // After the app's start (twinui.toml `start-in-background`), which makes its channels:
        // a process this started (the notification coming back) runs it first.
        TwinStart.afterStart { if (stop) stop() else show(ongoing!!) }
        return if (stop) START_NOT_STICKY else START_REDELIVER_INTENT
    }

    private fun stop() {
        handler.removeCallbacksAndMessages(null)
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    private fun show(ongoing: StoredOngoing) {
        handler.removeCallbacksAndMessages(null)
        ensureChannel(this, ongoing.channel, NotificationManager.IMPORTANCE_LOW)
        val leftMs = ongoing.endsAtMs?.let { it - System.currentTimeMillis() }
        val type = if (Build.VERSION.SDK_INT >= 34) ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE else 0
        try {
            ServiceCompat.startForeground(this, NOTIFICATION_ID, notification(ongoing, leftMs), type)
        } catch (e: RuntimeException) {
            // Refused (started from the background, say): the alerts still stand.
            Log.w(TAG, "The ongoing notification was refused", e)
            stopSelf()
            return
        }
        if (leftMs != null && leftMs > 0) {
            handler.postDelayed({
                getSystemService(NotificationManager::class.java).notify(NOTIFICATION_ID, notification(ongoing, 0))
            }, leftMs)
        }
    }

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        super.onDestroy()
    }

    /** Counting down with [leftMs] to go; with 0 or less, ended; with null, no countdown. */
    private fun notification(ongoing: StoredOngoing, leftMs: Long?): Notification {
        val ended = leftMs != null && leftMs <= 0
        val launch = packageManager.getLaunchIntentForPackage(packageName)
            ?.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            ?.putExtra(Alerts.EXTRA_OPENED, 0)
        val content = launch?.let { PendingIntent.getActivity(this, NOTIFICATION_ID, it, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE) }
        val body = if (ended) ongoing.endedBody else ongoing.body
        return NotificationCompat.Builder(this, ongoing.channel)
            .setSmallIcon(R.drawable.twin_notification)
            .setContentTitle(if (ended) ongoing.endedTitle else ongoing.title)
            .setContentText(body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(body))
            .apply {
                if (leftMs != null && leftMs > 0) {
                    // The system counts down to a time on the phone's clock. Its chronometer
                    // drops the part second, so aim 999 ms later to show whole seconds left.
                    setWhen(System.currentTimeMillis() + leftMs + 999)
                    setShowWhen(true)
                    setUsesChronometer(true)
                    setChronometerCountDown(true)
                } else {
                    setShowWhen(false)
                }
            }
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .setCategory(NotificationCompat.CATEGORY_STOPWATCH)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            // Shown at once, not after the 10 seconds Android 12+ may wait.
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
            .apply { content?.let(::setContentIntent) }
            .build()
    }

    companion object {
        private const val ACTION_STOP = "dev.twinui.notifications.STOP_ONGOING"
        private const val EXTRA_ONGOING = "twinui.ongoing"
        private const val PREFS = "twinui.notifications.ongoing"
        private const val NOTIFICATION_ID = 0x7417

        internal fun show(context: Context, ongoing: StoredOngoing): Boolean {
            prefs(context).edit().putString("ongoing", ongoing.toJson()).apply()
            return start(context, ongoing)
        }

        /** As a command, not stopService: a service stopped before it reached the foreground crashes the app. */
        internal fun hide(context: Context) {
            prefs(context).edit().remove("ongoing").apply()
            runCatching { context.startService(Intent(context, OngoingService::class.java).setAction(ACTION_STOP)) }
                .onFailure { Log.w(TAG, "The ongoing notification couldn't stop", it) }
        }

        /** After a restart: the ongoing notification that was showing, if any. */
        internal fun restore(context: Context) {
            prefs(context).getString("ongoing", null)?.let(StoredOngoing::parse)?.let { start(context, it) }
        }

        private fun start(context: Context, ongoing: StoredOngoing): Boolean {
            val intent = Intent(context, OngoingService::class.java).putExtra(EXTRA_ONGOING, ongoing.toJson())
            return runCatching { ContextCompat.startForegroundService(context, intent) }
                .onFailure { Log.w(TAG, "The ongoing notification couldn't start", it) }
                .isSuccess
        }

        private fun prefs(context: Context) = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
    }
}
