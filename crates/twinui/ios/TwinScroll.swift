// twinui runtime: a Scroll's `scrolled:` field.

import SwiftUI

extension View {
    /// On a ScrollView's content, the ScrollView named `space` (`.coordinateSpace(name:)`):
    /// `scrolled` is true while the content is more than 10 points past its top.
    func twinScrolled(_ scrolled: Binding<Bool>, in space: String) -> some View {
        background(GeometryReader { geo in
            Color.clear.preference(key: TwinScrollOffset.self, value: -geo.frame(in: .named(space)).minY)
        })
        .onPreferenceChange(TwinScrollOffset.self) { offset in
            if (offset > 10) != scrolled.wrappedValue { scrolled.wrappedValue = offset > 10 }
        }
    }
}

/// How far the content is scrolled, in points.
private struct TwinScrollOffset: PreferenceKey {
    static let defaultValue: CGFloat = 0
    static func reduce(value: inout CGFloat, nextValue: () -> CGFloat) { value = nextValue() }
}
