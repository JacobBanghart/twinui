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
        if let image = Self.load(path) {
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

    /// The file, or one of the same name in Documents: an update moves the app's container (a
    /// new UUID in its path), so a path saved before it no longer exists.
    private static func load(_ path: String) -> UIImage? {
        let file = path.hasPrefix("file:") ? (URL(string: path)?.path ?? "") : path
        guard !file.isEmpty else { return nil }
        if let image = UIImage(contentsOfFile: file) { return image }
        let documents = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        return UIImage(contentsOfFile: documents.appendingPathComponent((file as NSString).lastPathComponent).path)
    }
}
