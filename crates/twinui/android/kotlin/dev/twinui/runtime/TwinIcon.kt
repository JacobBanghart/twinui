package dev.twinui.runtime

import android.graphics.Bitmap
import androidx.compose.foundation.layout.Box
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.paint
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Canvas
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.ImageBitmapConfig
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.CanvasDrawScope
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.graphics.toolingGraphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.VectorPainter
import androidx.compose.ui.graphics.vector.rememberVectorPainter
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import kotlin.math.ceil

/**
 * The screen's Icon: Material's `Icon(imageVector)`, drawn the same, pixel for pixel, except
 * that every Icon of one vector at one size draws the same bitmap.
 *
 * Material's gives each Icon a bitmap of its own (the vector rendered once, as an alpha mask,
 * then tinted as it's drawn), and those bitmaps are mutable, so the renderer uploads every one
 * again on each frame. Sixty contacts with three icons each were 160 of them, about 1 ms of
 * every frame on the render thread while the list scrolled. Here the mask is rendered once per
 * vector and size, by the vector's own painter, kept as an immutable bitmap the renderer
 * uploads once, and tinted per Icon as Material's is.
 *
 * For one-color vectors, as Material's icons all are: the mask keeps no color of its own.
 */
@Composable
fun TwinIcon(imageVector: ImageVector, contentDescription: String?, modifier: Modifier = Modifier, tint: Color = LocalContentColor.current) {
    val vector = rememberVectorPainter(imageVector)
    val painter = remember(imageVector, vector) { SharedVectorPainter(imageVector, vector) }
    val colorFilter = remember(tint) { if (tint == Color.Unspecified) null else ColorFilter.tint(tint) }
    val semantics = if (contentDescription != null) {
        Modifier.semantics {
            this.contentDescription = contentDescription
            this.role = Role.Image
        }
    } else {
        Modifier
    }
    // Material's Icon, less its default size: a vector always has an intrinsic size.
    Box(modifier.toolingGraphicsLayer().paint(painter, colorFilter = colorFilter, contentScale = ContentScale.Fit).then(semantics))
}

/** Draws [image]'s shared mask as VectorPainter draws its own: tinted, mirrored where it auto-mirrors. */
private class SharedVectorPainter(private val image: ImageVector, private val vector: VectorPainter) : Painter() {
    private var alpha = 1f
    private var colorFilter: ColorFilter? = null

    override val intrinsicSize: Size get() = vector.intrinsicSize

    override fun applyAlpha(alpha: Float): Boolean {
        this.alpha = alpha
        return true
    }

    override fun applyColorFilter(colorFilter: ColorFilter?): Boolean {
        this.colorFilter = colorFilter
        return true
    }

    override fun DrawScope.onDraw() {
        val mask = IconMasks.get(image, vector, size, this) ?: return
        // VectorPainter's tint without a filter: the vector's own color, opaque (Material's: black).
        val filter = colorFilter ?: Untinted
        val srcSize = IntSize(mask.width, mask.height)
        if (image.autoMirror && layoutDirection == LayoutDirection.Rtl) {
            scale(-1f, 1f) { drawImage(mask, srcSize = srcSize, alpha = alpha, colorFilter = filter) }
        } else {
            drawImage(mask, srcSize = srcSize, alpha = alpha, colorFilter = filter)
        }
    }
}

private val Untinted = ColorFilter.tint(Color.Black)

/** The masks, by vector and the size it's drawn at; only the main thread draws. */
private object IconMasks {
    private data class Key(val image: ImageVector, val width: Float, val height: Float)

    private val masks = HashMap<Key, ImageBitmap>()

    fun get(image: ImageVector, vector: VectorPainter, size: Size, density: Density): ImageBitmap? {
        val pixels = IntSize(ceil(size.width).toInt(), ceil(size.height).toInt())
        if (pixels.width <= 0 || pixels.height <= 0) return null
        return masks.getOrPut(Key(image, size.width, size.height)) {
            // The vector's painter renders its alpha mask at this size (its scale is the float
            // size over the viewport, its bitmap the size rounded up) and draws it here, opaque,
            // so this is a copy of the mask a Material Icon would have made.
            val drawn = ImageBitmap(pixels.width, pixels.height, ImageBitmapConfig.Alpha8)
            CanvasDrawScope().draw(density, LayoutDirection.Ltr, Canvas(drawn), size) {
                with(vector) { draw(size, colorFilter = Untinted) }
            }
            drawn.asAndroidBitmap().copy(Bitmap.Config.ALPHA_8, false).asImageBitmap().also { it.prepareToDraw() }
        }
    }
}
