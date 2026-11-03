// The app's own SwiftUI for `Native("FocusSlider", …)` in src/lib.rs: twinui has no slider.
// Its properties are in the order the view passes them (minutes, longest, label).

import SwiftUI

/// A whole number of minutes from 1 to `longest`; setting `minutes` sets the Rust field.
struct FocusSlider: View {
    @Binding var minutes: Double
    let longest: Double
    let label: String

    var body: some View {
        VStack(alignment: .leading) {
            Text("\(label): \(Int(max(minutes, 1))) min")
            Slider(value: Binding(get: { max(minutes, 1) }, set: { minutes = $0.rounded() }), in: 1...longest, step: 1)
                .accessibilityLabel(label)
        }
    }
}
