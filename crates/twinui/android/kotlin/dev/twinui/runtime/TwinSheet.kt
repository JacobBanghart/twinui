package dev.twinui.runtime

import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.SheetValue
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.Dp

/**
 * A Modal with `sheet: true`: Material's bottom sheet at its content's height, dragged down (or
 * tapped outside, or backed out of) to dismiss; with `dismissOutside` false it stays up until the
 * app hides it.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TwinSheet(onDismiss: () -> Unit, dismissOutside: Boolean, maxWidth: Dp = BottomSheetDefaults.SheetMaxWidth, content: @Composable ColumnScope.() -> Unit) {
    val state = rememberModalBottomSheetState(skipPartiallyExpanded = true, confirmValueChange = { dismissOutside || it != SheetValue.Hidden })
    ModalBottomSheet(onDismissRequest = onDismiss, sheetState = state, sheetMaxWidth = maxWidth, content = content)
}
