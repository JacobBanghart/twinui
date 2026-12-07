package dev.twinui.microphone

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import uniffi.twinui_microphone.ForegroundEvent
import uniffi.twinui_microphone.ForegroundNotice
import uniffi.twinui_microphone.microphoneForeground

/**
 * A foreground service of type microphone, so recordings keep hearing while the app is in the
 * background: Android 14+ requires one for that, and before it, it's what keeps the recorder from
 * being silenced. It records nothing itself (the adapter's AudioRecord does); it holds the
 * process's right to the microphone and shows a notification with a Stop action.
 *
 * Android allows starting it only while the app may use the microphone (an activity on screen,
 * an assistant session showing, a notification's action), so a refusal is reported, not thrown.
 * It doesn't come back after its process dies (START_NOT_STICKY): a restarted process can't hear
 * from the background anyway.
 */
class MicrophoneService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_SHOW -> show(intent)
            ACTION_USER_STOP -> {
                running = false
                microphoneForeground(ForegroundEvent.Stopped(true))
                finish()
            }
            else -> finish()
        }
        return START_NOT_STICKY
    }

    private fun show(intent: Intent) {
        val title = intent.getStringExtra(EXTRA_TITLE).orEmpty()
        val text = intent.getStringExtra(EXTRA_TEXT).orEmpty()
        val stop = intent.getStringExtra(EXTRA_STOP).orEmpty().ifEmpty { "Stop" }
        ensureChannel(intent.getStringExtra(EXTRA_CHANNEL).orEmpty().ifEmpty { title })
        val type = if (Build.VERSION.SDK_INT >= 30) ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE else 0
        try {
            ServiceCompat.startForeground(this, NOTIFICATION_ID, notification(title, text, stop), type)
            running = true
            microphoneForeground(ForegroundEvent.Started)
        } catch (e: RuntimeException) {
            // ForegroundServiceStartNotAllowedException, or a SecurityException without the
            // microphone (or from the background, Android 14+).
            Log.w(TAG, "The microphone service was refused", e)
            microphoneForeground(ForegroundEvent.Refused(e.toString()))
            running = false
            stopSelf()
        }
    }

    private fun finish() {
        val was = running
        running = false
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
        if (was) microphoneForeground(ForegroundEvent.Stopped(false))
    }

    override fun onDestroy() {
        // The system took it down (or the app stopped it before it reached the foreground).
        if (running) {
            running = false
            microphoneForeground(ForegroundEvent.Stopped(false))
        }
        super.onDestroy()
    }

    // Below Android 8 a notification has no channel.
    private fun ensureChannel(name: String) {
        if (Build.VERSION.SDK_INT < 26) return
        val manager = getSystemService(NotificationManager::class.java)
        if (manager.getNotificationChannel(CHANNEL) == null) {
            manager.createNotificationChannel(
                NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_LOW).apply { setShowBadge(false) },
            )
        }
    }

    private fun notification(title: String, text: String, stopLabel: String): Notification {
        val launch = packageManager.getLaunchIntentForPackage(packageName)
            ?.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
        val content = launch?.let { PendingIntent.getActivity(this, NOTIFICATION_ID, it, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE) }
        val stop = PendingIntent.getService(
            this, NOTIFICATION_ID + 1, Intent(this, MicrophoneService::class.java).setAction(ACTION_USER_STOP),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        return NotificationCompat.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.twinui_microphone_notice)
            .setContentTitle(title)
            .apply { if (text.isNotEmpty()) setContentText(text) }
            .addAction(0, stopLabel, stop)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setShowWhen(false)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
            .apply { content?.let(::setContentIntent) }
            .build()
    }

    companion object {
        private const val TAG = "twinui-microphone"
        private const val ACTION_SHOW = "dev.twinui.microphone.SHOW"
        private const val ACTION_STOP = "dev.twinui.microphone.STOP"
        private const val ACTION_USER_STOP = "dev.twinui.microphone.USER_STOP"
        private const val EXTRA_TITLE = "title"
        private const val EXTRA_TEXT = "text"
        private const val EXTRA_STOP = "stop"
        private const val EXTRA_CHANNEL = "channel"
        private const val CHANNEL = "twinui-microphone"
        private const val NOTIFICATION_ID = 0x7418

        @Volatile private var running = false

        fun start(context: Context, notice: ForegroundNotice): Boolean {
            val intent = Intent(context, MicrophoneService::class.java).setAction(ACTION_SHOW)
                .putExtra(EXTRA_TITLE, notice.title).putExtra(EXTRA_TEXT, notice.text)
                .putExtra(EXTRA_STOP, notice.stopLabel).putExtra(EXTRA_CHANNEL, notice.channelName)
            return runCatching { ContextCompat.startForegroundService(context, intent) }
                .onFailure {
                    Log.w(TAG, "The microphone service couldn't start", it)
                    microphoneForeground(ForegroundEvent.Refused(it.toString()))
                }
                .isSuccess
        }

        /** As a command, not stopService: a service stopped before it reached the foreground crashes the app. */
        fun stop(context: Context) {
            if (!running) return
            runCatching { context.startService(Intent(context, MicrophoneService::class.java).setAction(ACTION_STOP)) }
                .onFailure { Log.w(TAG, "The microphone service couldn't stop", it) }
        }
    }
}
