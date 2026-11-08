package dev.twinui.notifications

import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import dev.twinui.runtime.TwinStart
import org.json.JSONObject
import uniffi.twinui_notifications.Alert

private const val TAG = "twinui"

/** An alert as kept on disk until it's delivered or cancelled. */
internal data class StoredAlert(
    val id: Int,
    val channel: String,
    val title: String,
    val body: String,
    val atMs: Long,
    val timeSensitive: Boolean,
) {
    fun toJson(): String = JSONObject()
        .put("id", id).put("channel", channel).put("title", title).put("body", body)
        .put("atMs", atMs).put("timeSensitive", timeSensitive)
        .toString()

    companion object {
        fun from(alert: Alert) = StoredAlert(alert.id.toInt(), alert.channel, alert.title, alert.body, alert.atMs, alert.timeSensitive)

        fun parse(json: String): StoredAlert? = runCatching {
            val o = JSONObject(json)
            StoredAlert(o.getInt("id"), o.getString("channel"), o.getString("title"), o.getString("body"), o.getLong("atMs"), o.getBoolean("timeSensitive"))
        }.getOrNull()
    }
}

/**
 * Delivers alerts on time. Each pending alert is set up twice:
 *
 * - A timer in the process. For an alert due within [WAKE_WINDOW_MS] a partial wake lock keeps
 *   the CPU up until then, so it's on time while the process lives. In Doze, Android honours
 *   that lock only for a process with a foreground service, like the ongoing countdown.
 * - An alarm, the backstop for a process that's gone: exact where the app may set exact alarms
 *   (SCHEDULE_EXACT_ALARM, which the user gives, and which starts off from Android 14). Otherwise
 *   inexact, which Android may deliver some minutes late.
 *
 * Whichever comes first posts the alert and removes the other. Pending alerts are kept in
 * shared preferences, so a restart re-arms them (and posts what came due while off).
 */
internal object Alerts {
    const val EXTRA_ID = "twinui.alert"
    const val EXTRA_OPENED = "twinui.opened"
    private const val PREFS = "twinui.notifications.alerts"
    private const val NOTIFY_BASE = 0x7417_0000
    private const val NOTIFY_LAST = NOTIFY_BASE + 0xFFFF
    private const val WAKE_WINDOW_MS = 30 * 60_000L
    private const val WAKE_SPARE_MS = 30_000L

    private val timers = Handler(Looper.getMainLooper())
    private val tokens = mutableMapOf<Int, Any>()
    private var wakeLock: PowerManager.WakeLock? = null

    fun schedule(context: Context, alert: StoredAlert) {
        cancel(context, alert.id)
        prefs(context).edit().putString(alert.id.toString(), alert.toJson()).apply()
        arm(context, alert)
    }

    fun cancel(context: Context, id: Int) {
        unschedule(context, id)
        NotificationManagerCompat.from(context).cancel(NOTIFY_BASE + id)
        releaseWhenIdle(context)
    }

    /** Every alert still to come, and those that went off (as iOS's does). */
    fun cancelAll(context: Context) {
        pending(context).forEach { unschedule(context, it.id) }
        releaseWhenIdle(context)
        val manager = context.getSystemService(NotificationManager::class.java)
        manager.activeNotifications.filter { it.id in NOTIFY_BASE..NOTIFY_LAST }.forEach { manager.cancel(it.id) }
    }

    /** Sets every pending alert's timer and alarm again; posts those already due. */
    fun rearm(context: Context) {
        pending(context).forEach { arm(context, it) }
    }

    /** Posts the alert if it's still pending: the timer and the alarm both call this. */
    fun deliver(context: Context, id: Int) {
        val alert = prefs(context).getString(id.toString(), null)?.let(StoredAlert::parse) ?: return
        unschedule(context, id)
        post(context, alert)
        releaseWhenIdle(context)
    }

    private fun unschedule(context: Context, id: Int) {
        timers.removeCallbacksAndMessages(token(id))
        alarm(context, id, create = false)?.let {
            context.getSystemService(AlarmManager::class.java).cancel(it)
            it.cancel()
        }
        prefs(context).edit().remove(id.toString()).apply()
    }

    private fun arm(context: Context, alert: StoredAlert) {
        val delayMs = alert.atMs - System.currentTimeMillis()
        if (delayMs <= 0) {
            deliver(context, alert.id)
            return
        }
        val alarm = alarm(context, alert.id, create = true) ?: return
        setAlarm(context, SystemClock.elapsedRealtime() + delayMs, alarm)
        timers.postAtTime({ deliver(context, alert.id) }, token(alert.id), SystemClock.uptimeMillis() + delayMs)
        if (delayMs <= WAKE_WINDOW_MS) holdWakeLock(context, delayMs)
    }

    /** Exact if the app may; an elapsed-time alarm, which changing the phone's clock doesn't move. */
    private fun setAlarm(context: Context, atElapsedMs: Long, alarm: PendingIntent) {
        val alarms = context.getSystemService(AlarmManager::class.java)
        try {
            if (canScheduleExact(context)) {
                return alarms.setExactAndAllowWhileIdle(AlarmManager.ELAPSED_REALTIME_WAKEUP, atElapsedMs, alarm)
            }
        } catch (e: SecurityException) {
            Log.w(TAG, "Exact alarms were turned off just now", e)
        }
        alarms.setAndAllowWhileIdle(AlarmManager.ELAPSED_REALTIME_WAKEUP, atElapsedMs, alarm)
    }

    /** Allowed outright before Android 12, by the user's setting since. */
    fun canScheduleExact(context: Context): Boolean =
        Build.VERSION.SDK_INT < 31 || context.getSystemService(AlarmManager::class.java).canScheduleExactAlarms()

    @SuppressLint("MissingPermission") // Without the permission Android drops it; caught below.
    private fun post(context: Context, alert: StoredAlert) {
        ensureChannel(context, alert.channel)
        val launch = context.packageManager.getLaunchIntentForPackage(context.packageName) ?: return
        val open = launch
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            .putExtra(EXTRA_OPENED, alert.id)
        val content = PendingIntent.getActivity(context, alert.id, open, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        val notification = NotificationCompat.Builder(context, alert.channel)
            .setSmallIcon(R.drawable.twin_notification)
            .setContentTitle(alert.title)
            .setContentText(alert.body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(alert.body))
            .setPriority(if (alert.timeSensitive) NotificationCompat.PRIORITY_HIGH else NotificationCompat.PRIORITY_DEFAULT)
            // Do Not Disturb lets alarms through.
            .setCategory(if (alert.timeSensitive) NotificationCompat.CATEGORY_ALARM else NotificationCompat.CATEGORY_REMINDER)
            .setAutoCancel(true)
            .setContentIntent(content)
            .build()
        try {
            NotificationManagerCompat.from(context).notify(NOTIFY_BASE + alert.id, notification)
        } catch (e: SecurityException) {
            Log.w(TAG, "Notifications are off; alert ${alert.id} not shown", e)
        }
    }

    private fun pending(context: Context): List<StoredAlert> =
        prefs(context).all.values.mapNotNull { (it as? String)?.let(StoredAlert::parse) }

    /** The alert's alarm, if it's set (one-shot: gone once it went off). */
    private fun alarm(context: Context, id: Int, create: Boolean): PendingIntent? {
        val intent = Intent(context, AlarmReceiver::class.java).putExtra(EXTRA_ID, id)
        val flags = PendingIntent.FLAG_ONE_SHOT or PendingIntent.FLAG_IMMUTABLE or
            (if (create) PendingIntent.FLAG_UPDATE_CURRENT else PendingIntent.FLAG_NO_CREATE)
        return PendingIntent.getBroadcast(context, id, intent, flags)
    }

    private fun token(id: Int): Any = tokens.getOrPut(id) { Any() }

    private fun holdWakeLock(context: Context, delayMs: Long) {
        val lock = wakeLock ?: context.getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "twinui:alerts")
            .apply { setReferenceCounted(false) }
            .also { wakeLock = it }
        // Re-acquiring extends the timeout; the release below ends it once nothing is pending.
        lock.acquire(delayMs + WAKE_SPARE_MS)
    }

    private fun releaseWhenIdle(context: Context) {
        val due = pending(context).any { it.atMs - System.currentTimeMillis() <= WAKE_WINDOW_MS }
        if (!due) wakeLock?.takeIf { it.isHeld }?.release()
    }

    private fun prefs(context: Context) = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
}

/** A channel the app never created: a default one, so the alert isn't dropped. */
internal fun ensureChannel(context: Context, id: String, importance: Int = NotificationManager.IMPORTANCE_DEFAULT) {
    if (Build.VERSION.SDK_INT < 26) return
    val manager = context.getSystemService(NotificationManager::class.java)
    if (manager.getNotificationChannel(id) == null) {
        Log.w(TAG, "No channel \"$id\"; creating a default one (call twinui_notifications::channel first)")
        manager.createNotificationChannel(NotificationChannel(id, id, importance))
    }
}

/**
 * A receiver's [work] after the app's start (twinui.toml `start-in-background`), which makes its
 * channels: queued behind it rather than holding the main thread, with the broadcast kept open.
 */
private fun BroadcastReceiver.afterStart(work: () -> Unit) {
    val broadcast = goAsync()
    TwinStart.afterStart {
        try {
            work()
        } finally {
            broadcast.finish()
        }
    }
}

/** An alert's backstop alarm went off. */
class AlarmReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val id = intent.getIntExtra(Alerts.EXTRA_ID, -1)
        if (id >= 0) afterStart { Alerts.deliver(context, id) }
    }
}

/**
 * The user allowed exact alarms: alerts already set become exact now, not at the next launch.
 * (Taking it back stops the process, and the next launch re-arms them inexact.)
 */
class ExactAlarmReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = afterStart { Alerts.rearm(context) }
}

/** After a restart (or an update): alerts and the ongoing notification come back. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        // The application's onCreate has re-armed the alerts already; the ongoing service
        // may start from here (Android 12+ allows it from BOOT_COMPLETED). Android 15 and up send
        // it to an app leaving the stopped state too, at its launch.
        afterStart {
            Alerts.rearm(context)
            OngoingService.restore(context)
        }
    }
}
