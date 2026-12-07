// The gallery's own Compose for its `Native(…)` uses in src/lib.rs: one view per kind of argument
// a Native call can pass (a field, a getter, a bound field, an action, a string, a number; a row's
// item and indexed action), so building the gallery compiles each kind of call.
package dev.twinui.gallery

import androidx.compose.foundation.layout.Row
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.sp

@Composable
fun GalleryBadge(value: Double, caption: String, on: Boolean, onOnChange: (Boolean) -> Unit, tap: () -> Unit, words: String, size: Double, modifier: Modifier = Modifier) {
    Row(modifier) {
        Text("$words ${(value * 100).toInt()}% · $caption", fontSize = size.sp)
        Switch(checked = on, onCheckedChange = onOnChange)
        TextButton(onClick = tap) { Text("Open") }
    }
}

@Composable
fun GalleryRowMark(text: String, tap: () -> Unit, modifier: Modifier = Modifier) {
    TextButton(onClick = tap, modifier = modifier) { Text("• $text") }
}
