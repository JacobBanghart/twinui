// twinui runtime: what a view's `action:` is: the element as a Button's label, so it has a pressed
// state, as Compose's clickable has its ripple.

import SwiftUI

extension View {
    /// This view inside `shape` taps as a whole, and reads as one button. Its style draws nothing
    /// but the dimming while it's pressed: the view stays as the app drew it.
    func twinTappable<S: Shape>(in shape: S, action: @escaping () -> Void) -> some View {
        Button(action: action) { contentShape(shape) }
            .buttonStyle(TwinPressStyle())
    }
}

/// Not `.plain`, which also dims a disabled Button: the box model's `enabled` has dimmed it.
private struct TwinPressStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label.opacity(configuration.isPressed ? 0.7 : 1)
    }
}
