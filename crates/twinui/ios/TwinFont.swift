import SwiftUI
import UIKit

/// A theme.toml text style (the generated Tokens'): the system font at `size` points, scaled by
/// Dynamic Type as the UIKit style `relativeTo` is (to at most `maxScale` times its size), its
/// lines `line` points apart (scaled with it).
struct TwinFont {
    let size: CGFloat
    let line: CGFloat?
    let weight: UIFont.Weight
    let tracking: CGFloat
    let relativeTo: UIFont.TextStyle
    let maxScale: CGFloat?
}

extension View {
    /// The style, with the Text's own weight or tracking in place of the style's.
    func twinFont(_ style: TwinFont, weight: UIFont.Weight? = nil, tracking: CGFloat? = nil) -> some View {
        modifier(TwinFontModifier(style: style, weight: weight, tracking: tracking))
    }
}

private struct TwinFontModifier: ViewModifier {
    let style: TwinFont
    let weight: UIFont.Weight?
    let tracking: CGFloat?
    @Environment(\.dynamicTypeSize) private var dynamicType

    func body(content: Content) -> some View {
        let traits = UITraitCollection(preferredContentSizeCategory: UIContentSizeCategory(dynamicType))
        var size = UIFontMetrics(forTextStyle: style.relativeTo).scaledValue(for: style.size, compatibleWith: traits)
        if let most = style.maxScale { size = min(size, style.size * most) }
        let font = UIFont.systemFont(ofSize: size, weight: weight ?? style.weight)
        // The line height as RN and Compose lay it out: the spare height between lines, and
        // half of it above the first and below the last.
        let spare = style.line.map { max(0, $0 * size / style.size - font.lineHeight) } ?? 0
        return content
            .font(Font(font as CTFont))
            .tracking(tracking ?? style.tracking)
            .lineSpacing(spare)
            .padding(.vertical, spare / 2)
    }
}
