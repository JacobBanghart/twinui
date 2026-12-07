// The gallery's own SwiftUI for its `Native(…)` uses in src/lib.rs: one view per kind of argument
// a Native call can pass. Properties are in the order the view passes them.

import SwiftUI

struct GalleryBadge: View {
    let value: Double
    let caption: String
    @Binding var on: Bool
    let tap: () -> Void
    let words: String
    let size: Double

    var body: some View {
        HStack {
            Text("\(words) \(Int(value * 100))% · \(caption)").font(.system(size: size))
            Toggle("", isOn: $on).labelsHidden()
            Button("Open", action: tap)
        }
    }
}

struct GalleryRowMark: View {
    let text: String
    let tap: () -> Void

    var body: some View {
        Button("• \(text)", action: tap)
    }
}
