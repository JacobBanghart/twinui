import SwiftUI

/// A Span's words with a color behind them only, as a highlighter's (`Span(background:)`):
/// a Text's background would be its whole box.
func twinHighlighted(_ words: String, _ background: Color) -> Text {
    var run = AttributedString(words)
    run.swiftUI.backgroundColor = background
    return Text(run)
}
