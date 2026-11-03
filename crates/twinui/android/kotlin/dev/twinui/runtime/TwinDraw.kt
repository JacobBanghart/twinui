package dev.twinui.runtime

import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.inset
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** What a Card draws that Compose has no modifier for (the generated screens use these). */
object TwinDraw {
    /** A border in [dash]-long dashes, [dash] apart, inside the edge as `border` draws it. */
    fun dashedBorder(width: Dp, color: Color, shape: Shape, dash: Dp = 6.dp): Modifier = Modifier.drawBehind {
        val stroke = width.toPx()
        val effect = PathEffect.dashPathEffect(floatArrayOf(dash.toPx(), dash.toPx()))
        inset(stroke / 2) {
            drawOutline(shape.createOutline(size, layoutDirection, this), color, style = Stroke(stroke, pathEffect = effect))
        }
    }

    /** [fraction] (0 to 1) of the width from the left, filled with [color] behind the content. */
    fun sweep(fraction: Float, color: Color): Modifier = Modifier.drawBehind {
        drawRect(color, size = Size(size.width * fraction.coerceIn(0f, 1f), size.height))
    }
}
