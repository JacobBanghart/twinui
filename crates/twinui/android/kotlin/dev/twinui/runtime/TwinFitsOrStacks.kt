package dev.twinui.runtime

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.unit.Constraints

/**
 * A Row with `stacks: true`: [row] if its children fit side by side at their natural widths
 * (the row's max intrinsic width), else [column], the same children stacked. SwiftUI's
 * ViewThatFits(in: .horizontal) { HStack; VStack }. Both are composed and only the one chosen is
 * measured and placed: the other has no size, no semantics and takes no input.
 */
@Composable
fun TwinFitsOrStacks(
    modifier: Modifier = Modifier,
    row: @Composable () -> Unit,
    column: @Composable () -> Unit,
) {
    Layout(contents = listOf(row, column), modifier = modifier) { (rows, columns), constraints ->
        val height = if (constraints.hasBoundedHeight) constraints.maxHeight else Constraints.Infinity
        val fits = !constraints.hasBoundedWidth || rows.all { it.maxIntrinsicWidth(height) <= constraints.maxWidth }
        val placeables = (if (fits) rows else columns).map { it.measure(constraints) }
        val width = (placeables.maxOfOrNull { it.width } ?: 0).coerceIn(constraints.minWidth, constraints.maxWidth)
        val tall = (placeables.maxOfOrNull { it.height } ?: 0).coerceIn(constraints.minHeight, constraints.maxHeight)
        layout(width, tall) {
            placeables.forEach { it.placeRelative(0, 0) }
        }
    }
}
