// twinui runtime: what a view's `action:` is: the element as a Button's label, so it has a pressed
// state, as Compose's clickable has its ripple.

import SwiftUI

extension View {
    /// This view inside `shape` taps as a whole, and reads as one button. The plain style draws
    /// nothing but the dimming while it's pressed: the view stays as the app drew it.
    func twinTappable<S: Shape>(in shape: S, action: @escaping () -> Void) -> some View {
        Button(action: action) { contentShape(shape) }
            .buttonStyle(.plain)
    }
}
