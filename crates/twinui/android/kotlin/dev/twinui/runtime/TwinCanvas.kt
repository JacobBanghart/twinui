// twinui runtime: the GPU canvas a screen embeds (Canvas elements).
@file:Suppress("ktlint")

package dev.twinui.runtime

import android.view.Surface
import androidx.compose.foundation.AndroidEmbeddedExternalSurface
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.semantics.clearAndSetSemantics
import kotlinx.coroutines.channels.Channel

/** What a generated canvas object does; [TwinCanvas] drives it. */
interface TwinSurfaceTarget {
    fun attachAndroid(window: ULong, width: UInt, height: UInt): Boolean
    fun resize(width: UInt, height: UInt)
    /** Draws if there's something new; returns whether to keep asking for frames. */
    fun render(time: Double): Boolean
    fun detach()
}

/** The JNI entry points the Rust runtime exports (UniFFI's own calls go through JNA). */
object TwinNative {
    private var loaded = false

    @Synchronized
    fun load(library: String) {
        if (!loaded) {
            System.loadLibrary(library)
            loaded = true
        }
    }

    /** `ANativeWindow_fromSurface`: a window reference that `attachAndroid` takes ownership of. */
    @JvmStatic
    external fun windowFromSurface(surface: Surface): Long
}

/**
 * A GPU surface Rust draws into (wgpu), redrawn on every Compose frame while it's on screen.
 * A TextureView rather than a SurfaceView, so it clips, scrolls and animates with the UI.
 *
 * [modifier] goes on a Compose Box around the view: semantics set on the interop view itself
 * never reach TalkBack, so the canvas's label and value live on the Box.
 */
@Composable
fun TwinCanvas(target: TwinSurfaceTarget, gate: TwinFrameGate, modifier: Modifier = Modifier) {
    Box(modifier) {
        TwinSurface(target, gate, Modifier.fillMaxSize().clearAndSetSemantics {})
    }
}

/**
 * Wakes a canvas that stopped asking for frames because nothing it shows was changing. The
 * generated store opens it on every state change; a resize opens it too.
 */
class TwinFrameGate {
    private val signal = Channel<Unit>(Channel.CONFLATED)

    fun open() {
        signal.trySend(Unit)
    }

    internal suspend fun await() {
        signal.receive()
    }
}

/**
 * Whether any of the canvas is in the window. A TextureView that isn't drawn (scrolled out of
 * sight) takes none of the frames sent to it, and once its few buffers are full the next frame
 * blocks the UI thread for a second each time (dequeueBuffer's timeout), so the app never idles.
 */
private class TwinShown(private val gate: TwinFrameGate) {
    var visible = false
        private set

    fun update(visible: Boolean) {
        if (visible && !this.visible) gate.open()
        this.visible = visible
    }
}

@Composable
private fun TwinSurface(target: TwinSurfaceTarget, gate: TwinFrameGate, modifier: Modifier) {
    val shown = remember(gate) { TwinShown(gate) }
    AndroidEmbeddedExternalSurface(modifier = modifier.onGloballyPositioned { shown.update(!it.boundsInWindow().isEmpty) }) {
        onSurface { surface, width, height ->
            val window = TwinNative.windowFromSurface(surface)
            if (window == 0L || !target.attachAndroid(window.toULong(), width.toUInt(), height.toUInt())) {
                return@onSurface
            }
            surface.onChanged { newWidth, newHeight ->
                target.resize(newWidth.toUInt(), newHeight.toUInt())
                gate.open()
            }
            surface.onDestroyed { target.detach() }
            // A frame per display refresh while Rust asks for more and the canvas is in sight;
            // otherwise no frames (and no CPU) until the gate opens (coming into sight opens it).
            while (true) {
                val more = shown.visible && withFrameNanos { nanos -> target.render(nanos / 1e9) }
                if (!more) gate.await()
            }
        }
    }
}
