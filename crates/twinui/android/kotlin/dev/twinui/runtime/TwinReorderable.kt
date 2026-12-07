package dev.twinui.runtime

import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.zIndex

/**
 * `for row, index in rows, reorder: moved { … }`: long-press a row and drag it; it swaps with
 * each neighbour it passes the middle of, and [onMove] gets (from, to) when it's dropped
 * somewhere new. The rows are a plain Column (inside the screen's scroll): for the handful of
 * rows such lists have. [row] gets each row's index in [items], which is Rust's until the move.
 */
@Composable
fun <T> TwinReorderable(items: List<T>, onMove: (from: Int, to: Int) -> Unit, row: @Composable (index: Int, item: T) -> Unit) {
    // The order on screen, as indices into items; Rust's new list replaces it after a move.
    var order by remember(items) { mutableStateOf(items.indices.toList()) }
    var dragging by remember { mutableStateOf<Int?>(null) }
    var offset by remember { mutableFloatStateOf(0f) }
    val heights = remember { mutableStateMapOf<Int, Int>() }
    val move by rememberUpdatedState(onMove)
    val haptics = LocalHapticFeedback.current

    Column(Modifier.fillMaxWidth()) {
        order.forEach { index ->
            // key(): a swap moves this row's composition (and the gesture in flight) with it.
            key(index) {
                val lifted = index == dragging
                Box(
                    Modifier
                        .fillMaxWidth()
                        .zIndex(if (lifted) 1f else 0f)
                        .graphicsLayer {
                            translationY = if (lifted) offset else 0f
                            scaleX = if (lifted) 1.02f else 1f
                            scaleY = if (lifted) 1.02f else 1f
                            alpha = if (lifted) 0.98f else 1f
                        }
                        .onSizeChanged { heights[index] = it.height }
                        // Restarted with each new list: the gesture reads this composition's order.
                        .pointerInput(index, items) {
                            detectDragGesturesAfterLongPress(
                                onDragStart = {
                                    haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                                    dragging = index
                                    offset = 0f
                                },
                                onDrag = { change, amount ->
                                    change.consume()
                                    offset += amount.y
                                    val at = order.indexOf(index)
                                    if (offset > 0 && at < order.lastIndex) {
                                        val next = heights[order[at + 1]] ?: return@detectDragGesturesAfterLongPress
                                        if (offset > next / 2f) {
                                            order = order.toMutableList().apply { add(at + 1, removeAt(at)) }
                                            offset -= next
                                        }
                                    } else if (offset < 0 && at > 0) {
                                        val previous = heights[order[at - 1]] ?: return@detectDragGesturesAfterLongPress
                                        if (-offset > previous / 2f) {
                                            order = order.toMutableList().apply { add(at - 1, removeAt(at)) }
                                            offset += previous
                                        }
                                    }
                                },
                                onDragEnd = {
                                    dragging = null
                                    offset = 0f
                                    val to = order.indexOf(index)
                                    if (to != index) move(index, to)
                                },
                                onDragCancel = {
                                    dragging = null
                                    offset = 0f
                                    order = items.indices.toList()
                                },
                            )
                        },
                ) { row(index, items[index]) }
            }
        }
    }
}
