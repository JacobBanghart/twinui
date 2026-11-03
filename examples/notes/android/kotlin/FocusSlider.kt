// The app's own Compose for `Native("FocusSlider", …)` in src/lib.rs: twinui has no slider.
// twinui puts this file beside the generated screens, in their package (the app's id).
package dev.twinui.notes

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import kotlin.math.roundToInt

/** A whole number of minutes from 1 to `longest`; `onMinutesChange` sets the Rust field. */
@Composable
fun FocusSlider(minutes: Double, onMinutesChange: (Double) -> Unit, longest: Double, label: String, modifier: Modifier = Modifier) {
    val shown = minutes.coerceIn(1.0, longest)
    Column(modifier) {
        Text("$label: ${shown.roundToInt()} min")
        Slider(
            value = shown.toFloat(),
            onValueChange = { onMinutesChange(it.roundToInt().toDouble()) },
            valueRange = 1f..longest.toFloat(),
            steps = longest.toInt() - 2,
            modifier = Modifier.semantics { contentDescription = label },
        )
    }
}
