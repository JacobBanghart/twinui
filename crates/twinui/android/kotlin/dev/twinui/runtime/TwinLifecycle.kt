package dev.twinui.runtime

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import kotlinx.coroutines.delay

/**
 * Where a screen is in its lifecycle, as `screen!`'s view hooks name it. The same steps as
 * iOS's (TwinLifecycle.swift):
 *
 * - **entered**: on top of the navigation stack (pushed, uncovered by a pop, the first screen).
 * - **started**: and the app in the foreground (the activity started; iOS: not .background).
 * - **resumed**: and interactive (the activity resumed; iOS: .active). The shade, a permission
 *   dialog or a link opened pauses it, but it's still started.
 */
enum class TwinPhase { Gone, Entered, Started, Resumed }

/** The actions a screen gave for each step; any may be missing. */
class TwinHooks(
    val onEnter: (() -> Unit)?,
    val onExit: (() -> Unit)?,
    val onStart: (() -> Unit)?,
    val onStop: (() -> Unit)?,
    val onResume: (() -> Unit)?,
    val onPause: (() -> Unit)?,
)

/**
 * Each screen's phase, by its navigation entry (`Contact#7`: two visits to a screen are two
 * entries), for the process: kept across an activity recreated for a configuration change
 * (rotation, dark mode), as the screen's state in Rust is, so that calls nothing. A new process
 * starts every screen from Gone.
 */
object TwinLifecycle {
    private val phases = mutableStateMapOf<String, TwinPhase>()

    fun phase(route: String): TwinPhase = phases[route] ?: TwinPhase.Gone

    /** Whether a screen has entered in this process; not state, so reading it recomposes nothing. */
    private var entered = false

    /** No screen has entered yet in this process. */
    internal fun first(): Boolean = !entered

    /** Up or down to `target` a step at a time, calling each step's action: enter, start, resume … pause, stop, exit. */
    internal fun move(route: String, target: TwinPhase, hooks: TwinHooks) {
        var phase = phase(route)
        while (phase != target) {
            if (phase < target) {
                phase = TwinPhase.entries[phase.ordinal + 1]
                phases[route] = phase
                entered = true
                when (phase) {
                    TwinPhase.Entered -> hooks.onEnter?.invoke()
                    TwinPhase.Started -> hooks.onStart?.invoke()
                    TwinPhase.Resumed -> hooks.onResume?.invoke()
                    TwinPhase.Gone -> {}
                }
            } else {
                val from = phase
                phase = TwinPhase.entries[phase.ordinal - 1]
                if (phase == TwinPhase.Gone) phases.remove(route) else phases[route] = phase
                when (from) {
                    TwinPhase.Resumed -> hooks.onPause?.invoke()
                    TwinPhase.Started -> hooks.onStop?.invoke()
                    TwinPhase.Entered -> hooks.onExit?.invoke()
                    TwinPhase.Gone -> {}
                }
            }
        }
    }

    /** At least `target` (an activity coming up), never down. */
    internal fun raise(route: String, target: TwinPhase, hooks: TwinHooks) {
        if (phase(route) < target) move(route, target, hooks)
    }

    /** At most `target` (an activity going down), never up. */
    internal fun lower(route: String, target: TwinPhase, hooks: TwinHooks) {
        if (phase(route) > target) move(route, target, hooks)
    }
}

/**
 * Runs a screen's hooks (see [TwinPhase]) from the navigation stack and the activity's
 * lifecycle, and `onTick` every second while the screen is started (the first at the start).
 * The generated screen calls it with its route.
 */
@Composable
fun TwinScreenLifecycle(
    route: String,
    onEnter: (() -> Unit)? = null,
    onExit: (() -> Unit)? = null,
    onStart: (() -> Unit)? = null,
    onStop: (() -> Unit)? = null,
    onResume: (() -> Unit)? = null,
    onPause: (() -> Unit)? = null,
    onTick: (() -> Unit)? = null,
) {
    val hooks by rememberUpdatedState(TwinHooks(onEnter, onExit, onStart, onStop, onResume, onPause))
    // The host says which visit this is; a tab switched away covers it, as a push does.
    @Suppress("NAME_SHADOWING")
    val route = LocalTwinEntry.current ?: route
    // Outside a TwinNavHost (a preview, a test), the screen is the top.
    val top = TwinNavigation.state.stack.isEmpty() || TwinNavigation.showing(route)
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    val activity = LocalContext.current.activity()
    // The process's first screen enters as it first composes, as iOS's onAppear does, rather
    // than after its first frame: what its on_enter loads is in that frame, so the splash gives
    // way to the screen with its data, never to an empty one. Nothing is leaving it, and the
    // effect below finds it entered. Later screens enter after composing, once the one they
    // cover has left. The app is then fully drawn with that frame (time to full display), for
    // what on_enter loads at once; a load it starts in a task lands later.
    if (top && TwinLifecycle.first()) {
        TwinLifecycle.raise(route, TwinPhase.Entered, hooks)
        activity?.reportFullyDrawn()
    }
    DisposableEffect(lifecycle, top) {
        // An activity going for a configuration change: a new one is coming with the same screen.
        fun recreating() = activity?.isChangingConfigurations == true
        if (top) TwinLifecycle.raise(route, TwinPhase.Entered, hooks)
        val observer = LifecycleEventObserver { _, event ->
            if (!top) return@LifecycleEventObserver
            when (event) {
                Lifecycle.Event.ON_START -> TwinLifecycle.raise(route, TwinPhase.Started, hooks)
                Lifecycle.Event.ON_RESUME -> TwinLifecycle.raise(route, TwinPhase.Resumed, hooks)
                Lifecycle.Event.ON_PAUSE -> if (!recreating()) TwinLifecycle.lower(route, TwinPhase.Started, hooks)
                Lifecycle.Event.ON_STOP -> if (!recreating()) TwinLifecycle.lower(route, TwinPhase.Entered, hooks)
                else -> {}
            }
        }
        // Delivers the events up to the activity's current state now.
        lifecycle.addObserver(observer)
        onDispose {
            lifecycle.removeObserver(observer)
            // Popped or covered (or `top` changed): pause, stop and exit, in that order.
            if (!recreating()) TwinLifecycle.lower(route, TwinPhase.Gone, hooks)
        }
    }
    if (onTick != null) {
        val tick by rememberUpdatedState(onTick)
        val ticking = TwinLifecycle.phase(route) >= TwinPhase.Started
        LaunchedEffect(ticking) {
            while (ticking) {
                tick()
                delay(1000)
            }
        }
    }
}

private tailrec fun Context.activity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.activity()
    else -> null
}
