// twinui's Android runtime, written by twinui-gen next to the generated screens. Do not edit.
@file:Suppress("ktlint")

package dev.twinui.runtime

import android.view.Surface
import androidx.compose.foundation.AndroidEmbeddedExternalSurface
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics

/** What a generated canvas object does; [TwinCanvas] drives it. */
interface TwinSurfaceTarget {
    fun attachAndroid(window: ULong, width: UInt, height: UInt): Boolean
    fun resize(width: UInt, height: UInt)
    fun render(time: Double)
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
fun TwinCanvas(target: TwinSurfaceTarget, modifier: Modifier = Modifier) {
    Box(modifier) {
        TwinSurface(target, Modifier.fillMaxSize().clearAndSetSemantics {})
    }
}

@Composable
private fun TwinSurface(target: TwinSurfaceTarget, modifier: Modifier) {
    AndroidEmbeddedExternalSurface(modifier = modifier) {
        onSurface { surface, width, height ->
            val window = TwinNative.windowFromSurface(surface)
            if (window == 0L || !target.attachAndroid(window.toULong(), width.toUInt(), height.toUInt())) {
                return@onSurface
            }
            surface.onChanged { newWidth, newHeight -> target.resize(newWidth.toUInt(), newHeight.toUInt()) }
            surface.onDestroyed { target.detach() }
            while (true) {
                withFrameNanos { nanos -> target.render(nanos / 1e9) }
            }
        }
    }
}
