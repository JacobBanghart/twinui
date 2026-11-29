package dev.twinui.assistant

import android.app.Activity
import android.app.Application
import android.app.role.RoleManager
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.service.voice.VoiceInteractionService
import android.service.voice.VoiceInteractionSession
import android.service.voice.VoiceInteractionSessionService
import android.speech.RecognitionService
import android.util.Log
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.TextView
import dev.twinui.runtime.TwinRuntime
import uniffi.twinui_assistant.AssistantError
import uniffi.twinui_assistant.AssistantEvent
import uniffi.twinui_assistant.AssistantIntent
import uniffi.twinui_assistant.AssistantPlatform
import uniffi.twinui_assistant.AssistantSource
import uniffi.twinui_assistant.assistantEvent
import uniffi.twinui_assistant.installAssistantPlatform

private const val TAG = "twinui"

/** twinui-assistant on Android. The generated application class installs it at startup. */
object TwinAssistant {
    internal lateinit var app: Application
    private val main = Handler(Looper.getMainLooper())

    /** The card's text: the app's, or twinui.toml's [assistant] status until it sets one. */
    @Volatile internal var status: String = ""

    // Touched on the main thread only.
    internal var service: TwinInteractionService? = null
    internal var session: TwinSession? = null
    internal var fallback: TwinFallbackActivity? = null
    private val cards = mutableSetOf<TextView>()

    fun install(application: Application) {
        app = application
        status = application.getString(R.string.twinui_assistant_status)
        installAssistantPlatform(Adapter)
    }

    internal fun attach(card: TextView) {
        cards += card
        card.text = status
    }

    internal fun detach(card: TextView) {
        cards -= card
    }

    private object Adapter : AssistantPlatform {
        override fun isAssistant(): Boolean {
            if (Build.VERSION.SDK_INT >= 29) {
                return app.getSystemService(RoleManager::class.java)?.isRoleHeld(RoleManager.ROLE_ASSISTANT) == true
            }
            val current = Settings.Secure.getString(app.contentResolver, "voice_interaction_service").orEmpty()
            return ComponentName.unflattenFromString(current)?.packageName == app.packageName
        }

        override fun openSettings(): Boolean {
            // The default apps page; Android doesn't let an app ask for the assistant role.
            for (action in listOf(Settings.ACTION_MANAGE_DEFAULT_APPS_SETTINGS, Settings.ACTION_VOICE_INPUT_SETTINGS, Settings.ACTION_SETTINGS)) {
                if (start(Intent(action))) return true
            }
            return false
        }

        override fun showSession(): Boolean {
            if (!isAssistant()) return false
            main.post {
                val s = service
                if (s == null || !VoiceInteractionService.isActiveService(app, ComponentName(app, TwinInteractionService::class.java))) {
                    Log.w(TAG, "twinui-assistant: the assistant service isn't running")
                    return@post
                }
                s.showSession(Bundle(), VoiceInteractionSession.SHOW_WITH_ASSIST)
            }
            return true
        }

        override fun showFallback(): Boolean = start(Intent(app, TwinFallbackActivity::class.java))

        override fun setStatus(text: String) {
            status = text
            main.post { cards.forEach { it.text = text } }
        }

        override fun hide() {
            main.post {
                session?.hide()
                fallback?.finish()
            }
        }

        override fun startActivity(intent: AssistantIntent): AssistantError? {
            val own = intent.packageName == null || intent.packageName == app.packageName
            val start = Intent(intent.action ?: if (intent.uri != null) Intent.ACTION_VIEW else Intent.ACTION_MAIN)
            intent.uri?.let { start.data = Uri.parse(it) }
            intent.packageName?.let { start.setPackage(it) }
            intent.className?.let { start.setClassName(intent.packageName ?: app.packageName, it) }
            start.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            return try {
                val s = session
                // The session may start this app's own activities above it (and keeps showing).
                if (own && intent.className != null && s != null && Build.VERSION.SDK_INT >= 26) {
                    main.post { runCatching { s.startAssistantActivity(start) }.onFailure { Log.w(TAG, "twinui-assistant: $it") } }
                } else {
                    app.startActivity(start)
                }
                null
            } catch (e: ActivityNotFoundException) {
                AssistantError.NotFound
            } catch (e: SecurityException) {
                AssistantError.Denied
            } catch (e: RuntimeException) {
                AssistantError.Failed(e.toString())
            }
        }
    }

    private fun start(intent: Intent): Boolean {
        val activity = TwinRuntime.activity
        return try {
            if (activity != null) activity.startActivity(intent) else app.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            true
        } catch (e: ActivityNotFoundException) {
            false
        } catch (e: SecurityException) {
            Log.w(TAG, "twinui-assistant: $e")
            false
        }
    }

    internal fun event(event: AssistantEvent) = assistantEvent(event)

    /** A line of white text on a dark card, at the bottom of whatever it's in. */
    internal fun card(context: Context): Pair<FrameLayout, TextView> {
        val text = TextView(context).apply {
            setBackgroundColor(0xEE202124.toInt())
            setTextColor(0xFFFFFFFF.toInt())
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 18f)
            setPadding(48, 40, 48, 96)
        }
        val frame = FrameLayout(context).apply {
            addView(text, FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM))
        }
        return frame to text
    }
}

/** Bound by the system while the app is the assistant. */
class TwinInteractionService : VoiceInteractionService() {
    override fun onReady() {
        super.onReady()
        TwinAssistant.service = this
    }

    override fun onShutdown() {
        if (TwinAssistant.service === this) TwinAssistant.service = null
        super.onShutdown()
    }
}

class TwinSessionService : VoiceInteractionSessionService() {
    override fun onNewSession(args: Bundle?): VoiceInteractionSession = TwinSession(this)
}

/**
 * The card at the bottom. Not full screen: a full-screen session takes the app under it out of
 * the accessibility windows, so it couldn't be read or scrolled. Touches outside the card go to
 * the app under it.
 */
class TwinSession(context: Context) : VoiceInteractionSession(context) {
    private var text: TextView? = null

    override fun onPrepareShow(args: Bundle?, showFlags: Int) {
        super.onPrepareShow(args, showFlags)
        TwinAssistant.event(AssistantEvent.Preparing(AssistantSource.SESSION))
    }

    override fun onCreateContentView(): View {
        val (frame, card) = TwinAssistant.card(context)
        text = card
        return frame
    }

    override fun onShow(args: Bundle?, showFlags: Int) {
        super.onShow(args, showFlags)
        TwinAssistant.session = this
        text?.let(TwinAssistant::attach)
        window.window?.run {
            setLayout(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.WRAP_CONTENT)
            setGravity(Gravity.BOTTOM)
            addFlags(WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL)
            clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        }
        TwinAssistant.event(AssistantEvent.Shown(AssistantSource.SESSION))
    }

    override fun onHide() {
        text?.let(TwinAssistant::detach)
        if (TwinAssistant.session === this) TwinAssistant.session = null
        TwinAssistant.event(AssistantEvent.Hidden(AssistantSource.SESSION))
        super.onHide()
    }
}

/** The card as an activity: on screen, so the app may use the microphone. */
class TwinFallbackActivity : Activity() {
    private var text: TextView? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val (frame, card) = TwinAssistant.card(this)
        text = card
        setContentView(frame)
        window.run {
            setLayout(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.WRAP_CONTENT)
            setGravity(Gravity.BOTTOM)
            addFlags(WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL)
        }
    }

    override fun onStart() {
        super.onStart()
        TwinAssistant.fallback = this
        text?.let(TwinAssistant::attach)
        TwinAssistant.event(AssistantEvent.Shown(AssistantSource.FALLBACK))
    }

    override fun onStop() {
        text?.let(TwinAssistant::detach)
        if (TwinAssistant.fallback === this) TwinAssistant.fallback = null
        TwinAssistant.event(AssistantEvent.Hidden(AssistantSource.FALLBACK))
        super.onStop()
        // Off screen it's no use: the microphone needs it in front.
        if (!isFinishing) finish()
    }
}

/** Android requires an assistant to name a recognizer. Nothing uses this one. */
class TwinUnusedRecognitionService : RecognitionService() {
    override fun onStartListening(intent: Intent, callback: Callback) = Unit
    override fun onCancel(callback: Callback) = Unit
    override fun onStopListening(callback: Callback) = Unit
}
