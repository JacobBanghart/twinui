package dev.twinui.runtime

import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.isSp

/**
 * A theme.toml text style with `max_scale`: [style], scaled by the system's font size (Android
 * 14's nonlinear scaling included) to at most [maxScale] times its size, its line height with it.
 */
@Composable
fun cappedTextStyle(style: TextStyle, maxScale: Float): TextStyle {
    val density = LocalDensity.current
    return with(density) {
        val size = style.fontSize
        val most = (size.value * maxScale).dp
        if (size.toDp() <= most) return style
        style.copy(
            fontSize = most.toSp(),
            lineHeight = if (style.lineHeight.isSp) (style.lineHeight.value * maxScale).dp.toSp() else style.lineHeight,
        )
    }
}
