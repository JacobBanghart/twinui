package dev.twinui.runtime

import android.text.format.DateFormat
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.DateRange
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExposedDropdownMenuAnchorType
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TimePicker
import androidx.compose.material3.TimePickerDialog
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import java.time.Instant
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZoneOffset
import java.time.ZonedDateTime
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import kotlin.math.roundToInt
import kotlin.math.roundToLong

// twinui runtime: the inputs a view binds to a field (Picker, Segmented, Slider, DatePicker), as
// TwinInputs.swift draws them on iOS. Each is Material's own control; TalkBack reads its label and
// then its value.

/** What's in it takes [color] as its accent: Material's controls draw theirs in the scheme's primary. */
@Composable
fun TwinAccent(color: Color, content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = MaterialTheme.colorScheme.copy(primary = color), content = content)
}

/** One of [options], from Material's exposed dropdown: the field shows [title] and the one chosen. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TwinPicker(title: String, options: List<String>, selected: UInt, onSelect: (UInt) -> Unit, enabled: Boolean = true, modifier: Modifier = Modifier) {
    var expanded by remember { mutableStateOf(false) }
    val chosen = options.getOrNull(selected.toInt()) ?: ""
    ExposedDropdownMenuBox(expanded = expanded && enabled, onExpandedChange = { expanded = it && enabled }) {
        OutlinedTextField(
            value = chosen,
            onValueChange = {},
            readOnly = true,
            enabled = enabled,
            singleLine = true,
            label = { Text(title) },
            trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded && enabled) },
            modifier = modifier.menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable, enabled),
        )
        ExposedDropdownMenu(expanded = expanded && enabled, onDismissRequest = { expanded = false }) {
            options.forEachIndexed { index, option ->
                DropdownMenuItem(
                    text = { Text(option) },
                    onClick = {
                        expanded = false
                        if (index.toUInt() != selected) onSelect(index.toUInt())
                    },
                    contentPadding = ExposedDropdownMenuDefaults.ItemContentPadding,
                )
            }
        }
    }
}

/**
 * One of a few [options], from Material's segmented buttons. It shows no title: [label] is what
 * TalkBack reads with each segment, after the segment's own words and whether it's chosen.
 */
@Composable
fun TwinSegmented(label: String, options: List<String>, selected: UInt, onSelect: (UInt) -> Unit, enabled: Boolean = true, modifier: Modifier = Modifier) {
    SingleChoiceSegmentedButtonRow(modifier = modifier) {
        options.forEachIndexed { index, option ->
            SegmentedButton(
                selected = index.toUInt() == selected,
                onClick = { if (index.toUInt() != selected) onSelect(index.toUInt()) },
                shape = SegmentedButtonDefaults.itemShape(index = index, count = options.size),
                enabled = enabled,
                // Read as the segment's words, then the control's: "Selected, °F, Units".
                label = { Text(option, maxLines = 1, modifier = Modifier.clearAndSetSemantics { contentDescription = "$option, $label" }) },
            )
        }
    }
}

/**
 * A number from [min] to [max], in [step]s from [min] or to any value. It shows no title: [label]
 * is what TalkBack reads, then [valueText] (Rust's words for the number) rather than a percentage.
 */
@Composable
fun TwinSlider(label: String, value: Double, onChange: (Double) -> Unit, min: Double, max: Double, step: Double?, valueText: String, enabled: Boolean = true, modifier: Modifier = Modifier) {
    // A range Rust computed upside down is one point, as on iOS.
    val top = maxOf(min, max)
    val steps = if (step != null && step > 0 && top > min) (((top - min) / step).roundToInt() - 1).coerceAtLeast(0) else 0
    // Compose moves a slider's own contentDescription to a child TalkBack doesn't read ("4,
    // Slider"), so the slider's semantics are written on a node around it, the label with them.
    val current = value.coerceIn(min, top)
    Box(
        modifier.clearAndSetSemantics {
            contentDescription = label
            stateDescription = valueText
            progressBarRangeInfo = ProgressBarRangeInfo(current.toFloat(), min.toFloat()..maxOf(top, min + 1).toFloat(), steps)
            if (enabled && top > min) {
                setProgress { target ->
                    val next = twinSnap(target.toDouble(), min, top, step)
                    if (next != value) onChange(next)
                    true
                }
            } else {
                disabled()
            }
        },
        propagateMinConstraints = true,
    ) {
        TwinSliderTrack(value = current, onChange = onChange, min = min, top = top, step = step, steps = steps, enabled = enabled)
    }
}

@Composable
private fun TwinSliderTrack(value: Double, onChange: (Double) -> Unit, min: Double, top: Double, step: Double?, steps: Int, enabled: Boolean) {
    Slider(
        value = value.toFloat(),
        onValueChange = {
            val next = twinSnap(it.toDouble(), min, top, step)
            if (next != value) onChange(next)
        },
        valueRange = min.toFloat()..(if (top > min) top else min + 1).toFloat(),
        steps = steps,
        enabled = enabled && top > min,
    )
}

/** [value] held to [min]..[max] and on a step, to 9 decimal places: a step of 0.1 gives 0.3. */
fun twinSnap(value: Double, min: Double, max: Double, step: Double?): Double {
    var v = value.coerceIn(min, max)
    if (step != null && step > 0) v = minOf(min + Math.round((v - min) / step) * step, max)
    return (v * 1e9).roundToLong() / 1e9
}

private const val DAY_MS = 86_400_000L

/** Material's "schedule" clock, which isn't among the core icons the runtime has. */
private val TwinClock: ImageVector by lazy {
    ImageVector.Builder(name = "TwinClock", defaultWidth = 24.dp, defaultHeight = 24.dp, viewportWidth = 24f, viewportHeight = 24f)
        .addPath(
            addPathNodes("M11.99,2C6.47,2 2,6.48 2,12s4.47,10 9.99,10C17.52,22 22,17.52 22,12S17.52,2 11.99,2zM12,20c-4.42,0 -8,-3.58 -8,-8s3.58,-8 8,-8 8,3.58 8,8 -3.58,8 -8,8zM12.5,7H11v6l5.25,3.15 0.75,-1.23 -4.5,-2.67z"),
            fill = SolidColor(Color.Black),
        )
        .build()
}

/** A day ([days] since 1970-01-01), in no time zone: a field that opens Material's DatePicker dialog. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TwinDatePicker(title: String, days: Int, onChange: (Int) -> Unit, enabled: Boolean = true, modifier: Modifier = Modifier) {
    var open by remember { mutableStateOf(false) }
    val day = LocalDate.ofEpochDay(days.toLong())
    TwinPickerField(title, twinDateText(day), Icons.Filled.DateRange, enabled, modifier) { open = true }
    if (open) {
        TwinDateDialog(day, onDismiss = { open = false }) { picked ->
            open = false
            val next = picked.toEpochDay().toInt()
            if (next != days) onChange(next)
        }
    }
}

/** A time of day ([minutes] since midnight), in no time zone: a field that opens Material's TimePicker dialog. */
@Composable
fun TwinTimePicker(title: String, minutes: Int, onChange: (Int) -> Unit, enabled: Boolean = true, modifier: Modifier = Modifier) {
    var open by remember { mutableStateOf(false) }
    val time = LocalTime.of(minutes.coerceIn(0, 1439) / 60, minutes.coerceIn(0, 1439) % 60)
    TwinPickerField(title, twinTimeText(time), TwinClock, enabled, modifier) { open = true }
    if (open) {
        TwinTimeDialog(title, time, onDismiss = { open = false }) { picked ->
            open = false
            val next = picked.hour * 60 + picked.minute
            if (next != minutes) onChange(next)
        }
    }
}

/**
 * A moment ([ms] since the Unix epoch), as a day and a time in the phone's time zone or UTC: a
 * field that opens the DatePicker dialog, then the TimePicker's. A moment picked is on the
 * minute, as on iOS.
 */
@Composable
fun TwinMomentPicker(title: String, ms: Long, utc: Boolean, onChange: (Long) -> Unit, enabled: Boolean = true, modifier: Modifier = Modifier) {
    // The phone's zone as it is now: read again whenever this draws.
    val zone: ZoneId = if (utc) ZoneOffset.UTC else ZoneId.systemDefault()
    val shown = Instant.ofEpochMilli(ms).atZone(zone)
    var step by remember { mutableStateOf(0) }
    var day by remember { mutableStateOf(shown.toLocalDate()) }
    TwinPickerField(title, "${twinDateText(shown.toLocalDate())} ${twinTimeText(shown.toLocalTime())}", Icons.Filled.DateRange, enabled, modifier) { step = 1 }
    when (step) {
        1 -> TwinDateDialog(shown.toLocalDate(), onDismiss = { step = 0 }) { picked ->
            day = picked
            step = 2
        }
        2 -> TwinTimeDialog(title, shown.toLocalTime(), onDismiss = { step = 0 }) { picked ->
            step = 0
            val next = ZonedDateTime.of(day, picked.withSecond(0).withNano(0), zone).toInstant().toEpochMilli()
            if (next != ms) onChange(next)
        }
    }
}

/**
 * The field a date or time picker shows: [title] as its label, [shown] as its value. A tap opens
 * the dialog, and TalkBack reads one button: the title and the value.
 */
@Composable
private fun TwinPickerField(title: String, shown: String, icon: ImageVector, enabled: Boolean, modifier: Modifier, onOpen: () -> Unit) {
    Box(
        modifier.clearAndSetSemantics {
            contentDescription = title
            stateDescription = shown
            role = Role.Button
            if (!enabled) disabled()
            onClick { if (enabled) onOpen(); enabled }
        },
        propagateMinConstraints = true,
    ) {
        OutlinedTextField(
            value = shown,
            onValueChange = {},
            readOnly = true,
            enabled = enabled,
            singleLine = true,
            label = { Text(title) },
            trailingIcon = { Icon(icon, contentDescription = null) },
        )
        // Over the field, which would take the tap for its text.
        Box(Modifier.matchParentSize().clickable(enabled = enabled, onClick = onOpen))
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun TwinDateDialog(day: LocalDate, onDismiss: () -> Unit, onPick: (LocalDate) -> Unit) {
    // Material shows 1900 to 2100 unless told: a day outside them widens it (it throws otherwise).
    val state = rememberDatePickerState(
        initialSelectedDateMillis = day.toEpochDay() * DAY_MS,
        yearRange = minOf(1900, day.year)..maxOf(2100, day.year),
    )
    DatePickerDialog(
        onDismissRequest = onDismiss,
        confirmButton = {
            TextButton(onClick = { state.selectedDateMillis?.let { onPick(LocalDate.ofEpochDay(Math.floorDiv(it, DAY_MS))) } ?: onDismiss() }) {
                Text(stringResource(android.R.string.ok))
            }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(android.R.string.cancel)) } },
    ) {
        DatePicker(state = state)
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun TwinTimeDialog(title: String, time: LocalTime, onDismiss: () -> Unit, onPick: (LocalTime) -> Unit) {
    val state = rememberTimePickerState(initialHour = time.hour, initialMinute = time.minute, is24Hour = DateFormat.is24HourFormat(LocalContext.current))
    TimePickerDialog(
        onDismissRequest = onDismiss,
        confirmButton = { TextButton(onClick = { onPick(LocalTime.of(state.hour, state.minute)) }) { Text(stringResource(android.R.string.ok)) } },
        title = { Text(title) },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(android.R.string.cancel)) } },
    ) {
        TimePicker(state = state)
    }
}

/** A day as the app's language writes it: "Nov 8, 2026". */
@Composable
private fun twinDateText(day: LocalDate): String =
    day.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM).withLocale(LocalConfiguration.current.locales[0]))

/** A time as the app's language writes it, on the phone's 12- or 24-hour clock: "9:05 AM", "09:05". */
@Composable
private fun twinTimeText(time: LocalTime): String {
    val locale = LocalConfiguration.current.locales[0]
    val skeleton = if (DateFormat.is24HourFormat(LocalContext.current)) "Hm" else "hm"
    return time.format(DateTimeFormatter.ofPattern(DateFormat.getBestDateTimePattern(locale, skeleton), locale))
}
