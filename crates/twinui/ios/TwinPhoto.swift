// The screen's Photo: a picture from a file (a path or a file:// URI), filling its frame.
// Nothing while it's empty or doesn't load.

import SwiftUI
import UIKit

struct TwinPhoto<S: Shape>: View {
    let path: String
    let size: CGFloat
    let shape: S
    let label: String?

    var body: some View {
        let file = path.hasPrefix("file:") ? (URL(string: path)?.path ?? "") : path
        if !file.isEmpty, let image = UIImage(contentsOfFile: file) {
            let picture = Image(uiImage: image)
                .resizable()
                .scaledToFill()
                .frame(width: size, height: size)
                .clipShape(shape)
            if let label {
                picture.accessibilityLabel(label)
            } else {
                picture.accessibilityHidden(true)
            }
        }
    }
}
