// twinui runtime: a Toggle is its whole row, as Compose's toggleable Row around a Switch is. A tap
// on its words flips it, not only one on the switch (a flow's `tapOn: "Platform client"` did
// nothing on iOS).

import SwiftUI

struct TwinToggleStyle: ToggleStyle {
    func makeBody(configuration: Configuration) -> some View {
        HStack {
            configuration.label
            Spacer(minLength: 0)
            // Drawn, not tapped: the row takes the tap (Compose's Switch has no onCheckedChange).
            Toggle("", isOn: configuration.$isOn)
                .toggleStyle(.switch)
                .labelsHidden()
                .allowsHitTesting(false)
        }
        .contentShape(Rectangle())
        .onTapGesture { configuration.isOn.toggle() }
        // VoiceOver and XCTest see one switch, its words as its label.
        .accessibilityRepresentation {
            Toggle(isOn: configuration.$isOn) { configuration.label }
                .toggleStyle(.switch)
        }
    }
}
