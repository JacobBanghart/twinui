// twinui runtime: the inputs a view binds to a field (Picker, Segmented, Slider, DatePicker), as
// TwinInputs.kt draws them on Android. Each is SwiftUI's own control; VoiceOver reads its label and
// then its value.

import SwiftUI

/// One of `options`, from a menu: the whole row (the title, the option chosen) opens it, as
/// Android's field does, and the menu checks the one chosen.
struct TwinPicker: View {
    let title: String
    let options: [String]
    @Binding var selection: UInt32
    var enabled = true

    var body: some View {
        let chosen = Int(selection) < options.count ? options[Int(selection)] : ""
        Menu {
            Picker(selection: $selection) {
                ForEach(Array(options.enumerated()), id: \.offset) { index, option in
                    Text(verbatim: option).tag(UInt32(index))
                }
            } label: {
                Text(verbatim: title)
            }
            .pickerStyle(.inline)
        } label: {
            HStack(spacing: 8) {
                Text(verbatim: title).foregroundStyle(Color.primary)
                Spacer(minLength: 0)
                Text(verbatim: chosen)
                Image(systemName: "chevron.up.chevron.down").imageScale(.small).accessibilityHidden(true)
            }
            .contentShape(Rectangle())
        }
        .disabled(!enabled)
        .accessibilityLabel(Text(verbatim: title))
        .accessibilityValue(Text(verbatim: chosen))
    }
}

/// One of a few `options`, from a row of segments. It shows no title: `label` is what VoiceOver
/// reads with the segment.
struct TwinSegmented: View {
    let label: String
    let options: [String]
    @Binding var selection: UInt32
    var enabled = true

    var body: some View {
        Picker(selection: $selection) {
            ForEach(Array(options.enumerated()), id: \.offset) { index, option in
                // Read as the segment's words, then the control's: "°F, Units", as on Android.
                Text(verbatim: option).accessibilityLabel(Text(verbatim: "\(option), \(label)")).tag(UInt32(index))
            }
        } label: {
            Text(verbatim: label)
        }
        .pickerStyle(.segmented)
        .disabled(!enabled)
        .accessibilityLabel(Text(verbatim: label))
    }
}

/// A number from `min` to `max`, in `step`s from `min` or to any value. It shows no title:
/// `label` is what VoiceOver reads, then `valueText` (Rust's words for the number) rather than a
/// percentage.
struct TwinSlider: View {
    let label: String
    @Binding var value: Double
    let min: Double
    let max: Double
    let step: Double?
    let valueText: String
    var enabled = true

    var body: some View {
        // A range Rust computed upside down is one point, as on Android.
        let top = Swift.max(min, max)
        let snapped = Binding(get: { Swift.min(Swift.max(value, min), top) }, set: { new in
            let next = twinSnap(new, min: min, max: top, step: step)
            if next != value { value = next }
        })
        Group {
            if let step, step > 0, top > min {
                Slider(value: snapped, in: min...top, step: step) { Text(verbatim: label) }
            } else if top > min {
                Slider(value: snapped, in: min...top) { Text(verbatim: label) }
            } else {
                Slider(value: .constant(min), in: min...(min + 1)) { Text(verbatim: label) }
            }
        }
        .disabled(!enabled)
        .accessibilityValue(Text(verbatim: valueText))
    }
}

/// `value` held to `min`…`max` and on a step, and written to 9 decimal places, so a step of 0.1
/// gives 0.3, not 0.30000000000000004.
func twinSnap(_ value: Double, min: Double, max: Double, step: Double?) -> Double {
    var v = Swift.min(Swift.max(value, min), max)
    if let step, step > 0 {
        v = Swift.min(min + ((v - min) / step).rounded() * step, max)
    }
    return (v * 1e9).rounded() / 1e9
}

private let twinUTC = TimeZone(identifier: "UTC")!

/// A day (`days` since 1970-01-01), in no time zone: SwiftUI's compact DatePicker, shown in UTC so
/// its midnight is the day itself wherever the phone is.
struct TwinDatePicker: View {
    let title: String
    @Binding var days: Int32
    var enabled = true

    var body: some View {
        let date = Binding(get: { Date(timeIntervalSince1970: Double(days) * 86_400) }, set: { new in
            let day = Int32((new.timeIntervalSince1970 / 86_400).rounded(.down))
            if day != days { days = day }
        })
        DatePicker(selection: date, displayedComponents: .date) { Text(verbatim: title) }
            .environment(\.timeZone, twinUTC)
            .disabled(!enabled)
    }
}

/// A time of day (`minutes` since midnight), in no time zone: the hour and minute of 1970-01-01
/// in UTC.
struct TwinTimePicker: View {
    let title: String
    @Binding var minutes: Int32
    var enabled = true

    var body: some View {
        let date = Binding(get: { Date(timeIntervalSince1970: Double(minutes) * 60) }, set: { new in
            let seconds = Int(new.timeIntervalSince1970.rounded(.down))
            let minute = Int32(((seconds % 86_400) + 86_400) % 86_400 / 60)
            if minute != minutes { minutes = minute }
        })
        DatePicker(selection: date, displayedComponents: .hourAndMinute) { Text(verbatim: title) }
            .environment(\.timeZone, twinUTC)
            .disabled(!enabled)
    }
}

/// A moment (`ms` since the Unix epoch), as a day and a time in the phone's time zone or UTC. A
/// moment picked is on the minute, as on Android.
struct TwinMomentPicker: View {
    let title: String
    @Binding var ms: Int64
    let utc: Bool
    var enabled = true

    var body: some View {
        let date = Binding(get: { Date(timeIntervalSince1970: Double(ms) / 1000) }, set: { new in
            let minute = Int64((new.timeIntervalSince1970 / 60).rounded(.down)) * 60_000
            if minute != ms { ms = minute }
        })
        DatePicker(selection: date, displayedComponents: [.date, .hourAndMinute]) { Text(verbatim: title) }
            .environment(\.timeZone, utc ? twinUTC : TimeZone.current)
            .disabled(!enabled)
    }
}
