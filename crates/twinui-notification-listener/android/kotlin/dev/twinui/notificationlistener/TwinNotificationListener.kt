package dev.twinui.notificationlistener

import android.app.ActivityOptions
import android.app.Application
import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.RemoteInput
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import android.util.Log
import androidx.core.app.NotificationCompat
import dev.twinui.runtime.TwinRuntime
import uniffi.twinui_notification_listener.ListenerError
import uniffi.twinui_notification_listener.ListenerEvent
import uniffi.twinui_notification_listener.ListenerMessage
import uniffi.twinui_notification_listener.ListenerNotification
import uniffi.twinui_notification_listener.NotificationListenerPlatform
import uniffi.twinui_notification_listener.installNotificationListenerPlatform
import uniffi.twinui_notification_listener.notificationListenerEvent

private const val TAG = "twinui"

/** twinui-notification-listener on Android. The generated application class installs it at startup. */
object TwinNotificationListener {
    internal lateinit var app: Application

    @Volatile internal var service: TwinListenerService? = null

    /** Empty: every app. */
    @Volatile private var packages: Set<String> = emptySet()

    /** Live notifications' typed-text actions, by key. */
    private val replies = HashMap<String, Notification.Action>()

    /** Content intents by key, kept after removal (the newest [KEPT_OPENERS]). */
    private val openers = object : LinkedHashMap<String, PendingIntent>() {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, PendingIntent>?) = size > KEPT_OPENERS
    }

    fun install(application: Application) {
        app = application
        installNotificationListenerPlatform(Adapter)
    }

    internal fun wanted(packageName: String) = packages.isEmpty() || packageName in packages

    /** Copies it, and keeps its actions. Null for an app that isn't wanted. */
    internal fun posted(posted: StatusBarNotification): ListenerNotification? {
        if (!wanted(posted.packageName)) return null
        val n = posted.notification
        val reply = replyAction(n)
        synchronized(this) {
            if (reply != null) replies[posted.key] = reply else replies.remove(posted.key)
            n.contentIntent?.let { openers.remove(posted.key); openers[posted.key] = it }
        }
        return copy(posted, reply != null)
    }

    internal fun removed(removed: StatusBarNotification): ListenerNotification? {
        synchronized(this) { replies.remove(removed.key) }
        if (!wanted(removed.packageName)) return null
        return copy(removed, false)
    }

    internal fun reset(active: List<StatusBarNotification>): List<ListenerNotification> {
        synchronized(this) { replies.clear() }
        return active.sortedBy { it.postTime }.mapNotNull(::posted)
    }

    internal fun disconnected() = synchronized(this) { replies.clear() }

    private object Adapter : NotificationListenerPlatform {
        override fun connected(): Boolean = service != null

        override fun accessGranted(): Boolean {
            val component = ComponentName(app, TwinListenerService::class.java)
            if (Build.VERSION.SDK_INT >= 27) {
                return app.getSystemService(NotificationManager::class.java)?.isNotificationListenerAccessGranted(component) == true
            }
            return Settings.Secure.getString(app.contentResolver, "enabled_notification_listeners").orEmpty()
                .split(':').any { it == component.flattenToString() }
        }

        override fun openSettings(): Boolean {
            val component = ComponentName(app, TwinListenerService::class.java)
            if (Build.VERSION.SDK_INT >= 30) {
                val detail = Intent(Settings.ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS)
                    .putExtra(Settings.EXTRA_NOTIFICATION_LISTENER_COMPONENT_NAME, component.flattenToString())
                if (start(detail)) return true
            }
            return start(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
        }

        override fun active(): List<ListenerNotification>? {
            val s = service ?: return null
            val all = try { s.activeNotifications.orEmpty().toList() } catch (_: SecurityException) { return null }
            return all.filter { wanted(it.packageName) }.sortedBy { it.postTime }.mapNotNull(::posted)
        }

        override fun reply(key: String, text: String): ListenerError? {
            if (service == null) return ListenerError.NotEnabled
            val action = synchronized(TwinNotificationListener) { replies[key] } ?: return ListenerError.Gone
            val inputs = action.remoteInputs.orEmpty().filter { it.allowFreeFormInput }
            if (inputs.isEmpty()) return ListenerError.NoAction
            val fillIn = Intent()
            RemoteInput.addResultsToIntent(inputs.toTypedArray(), fillIn, Bundle().apply { inputs.forEach { putCharSequence(it.resultKey, text) } })
            RemoteInput.setResultsSource(fillIn, RemoteInput.SOURCE_FREE_FORM_INPUT)
            return try {
                action.actionIntent.send(app, 0, fillIn)
                null
            } catch (_: PendingIntent.CanceledException) {
                synchronized(TwinNotificationListener) { replies.remove(key) }
                ListenerError.Expired
            } catch (e: RuntimeException) {
                ListenerError.Failed(e.toString())
            }
        }

        override fun openContent(key: String): ListenerError? {
            val intent = synchronized(TwinNotificationListener) { openers[key] } ?: return ListenerError.Gone
            // Lend the intent this app's right to start an activity from the background (an
            // accessibility service bound, the assistant role): Android 14 stopped doing it unasked.
            val options = ActivityOptions.makeBasic().apply {
                if (Build.VERSION.SDK_INT >= 36) {
                    setPendingIntentBackgroundActivityStartMode(ActivityOptions.MODE_BACKGROUND_ACTIVITY_START_ALLOW_ALWAYS)
                } else if (Build.VERSION.SDK_INT >= 34) {
                    @Suppress("DEPRECATION")
                    setPendingIntentBackgroundActivityStartMode(ActivityOptions.MODE_BACKGROUND_ACTIVITY_START_ALLOWED)
                }
            }.toBundle()
            return try {
                intent.send(app, 0, null, null, null, null, options)
                null
            } catch (_: PendingIntent.CanceledException) {
                synchronized(TwinNotificationListener) { openers.remove(key) }
                ListenerError.Expired
            } catch (e: SecurityException) {
                ListenerError.Denied
            } catch (e: RuntimeException) {
                ListenerError.Failed(e.toString())
            }
        }

        override fun forget(key: String) {
            synchronized(TwinNotificationListener) { openers.remove(key) }
        }

        override fun setPackages(packages: List<String>) {
            TwinNotificationListener.packages = packages.toSet()
        }
    }

    private fun start(intent: Intent): Boolean {
        val activity = TwinRuntime.activity
        return try {
            if (activity != null) activity.startActivity(intent) else app.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            true
        } catch (e: ActivityNotFoundException) {
            false
        }
    }

    /**
     * An action that takes typed text, preferring one marked as a reply. Some older apps put it
     * only in the Wear extension, so that is the fallback.
     */
    private fun replyAction(notification: Notification): Notification.Action? {
        fun typed(action: Notification.Action) =
            action.actionIntent != null && action.remoteInputs.orEmpty().any { it.allowFreeFormInput }
        val actions = notification.actions.orEmpty().filter(::typed)
        return actions.firstOrNull { Build.VERSION.SDK_INT >= 28 && it.semanticAction == Notification.Action.SEMANTIC_ACTION_REPLY }
            ?: actions.firstOrNull()
            ?: Notification.WearableExtender(notification).actions.firstOrNull(::typed)
    }

    private fun copy(posted: StatusBarNotification, canReply: Boolean): ListenerNotification {
        val n = posted.notification
        val extras = n.extras
        val style = runCatching { NotificationCompat.MessagingStyle.extractMessagingStyleFromNotification(n) }.getOrNull()
        val user = style?.user?.key
        val messages = style?.messages.orEmpty().mapNotNull { message ->
            val text = message.text?.toString() ?: return@mapNotNull null
            val person = message.person
            // No person, or the style's own user: the phone's user wrote it.
            val sender = person?.takeUnless { user != null && it.key == user }?.name?.toString()
            ListenerMessage(sender, text, message.timestamp)
        }
        return ListenerNotification(
            key = posted.key,
            packageName = posted.packageName,
            id = posted.id,
            tag = posted.tag,
            postTimeMs = posted.postTime,
            groupSummary = n.flags and Notification.FLAG_GROUP_SUMMARY != 0,
            ongoing = n.flags and Notification.FLAG_ONGOING_EVENT != 0,
            category = n.category,
            channelId = if (Build.VERSION.SDK_INT >= 26) n.channelId else null,
            shortcutId = if (Build.VERSION.SDK_INT >= 26) n.shortcutId else null,
            title = extras.getCharSequence(Notification.EXTRA_TITLE)?.toString(),
            text = extras.getCharSequence(Notification.EXTRA_TEXT)?.toString(),
            subText = extras.getCharSequence(Notification.EXTRA_SUB_TEXT)?.toString(),
            conversationTitle = style?.conversationTitle?.toString(),
            groupConversation = style?.isGroupConversation == true,
            messages = messages,
            canReply = canReply,
            canOpen = n.contentIntent != null,
        )
    }

    private const val KEPT_OPENERS = 500
}

/** The listener the user allows. It hands each event to Rust, in order, on its own thread. */
class TwinListenerService : NotificationListenerService() {
    override fun onListenerConnected() {
        TwinNotificationListener.service = this
        val active = try { activeNotifications.orEmpty().toList() } catch (e: SecurityException) {
            Log.w(TAG, "twinui-notification-listener: $e")
            emptyList()
        }
        notificationListenerEvent(ListenerEvent.Connected(TwinNotificationListener.reset(active)))
    }

    override fun onListenerDisconnected() {
        if (TwinNotificationListener.service === this) TwinNotificationListener.service = null
        TwinNotificationListener.disconnected()
        notificationListenerEvent(ListenerEvent.Disconnected)
    }

    override fun onNotificationPosted(posted: StatusBarNotification) {
        TwinNotificationListener.posted(posted)?.let { notificationListenerEvent(ListenerEvent.Posted(it)) }
    }

    override fun onNotificationRemoved(removed: StatusBarNotification) {
        TwinNotificationListener.removed(removed)?.let { notificationListenerEvent(ListenerEvent.Removed(it)) }
    }
}
