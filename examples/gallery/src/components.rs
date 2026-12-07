//! Shared components (src/components.rs, a module of the crate, read by screen! and the CLI):
//! an optional parameter left out in one use and given in another, and a component with
//! children, a named slot and an optional one.

twinui::components! {
    component Caption(words, lines?) {
        Text(words, style: label, color: muted, upper: true, lines: lines, heading: true)
    }

    // Children go where its body says `children`; `aside` is a named slot (`aside { … }` at a
    // use), which a use may leave out (`aside?`). Its words, test ID, action, bool and icon are
    // a function's parameters; `tint` is written into the function.
    component Panel(heading, symbol, tag, tap, open, tint, aside?) {
        Card(gap: sm, padding: md, background: card, border: card_border) {
            Card(action: tap, id: tag, padding: 0, background: card, border: card) {
                Row(gap: sm) {
                    Icon(symbol, size: 16, color: tint, decorative: true)
                    Text(heading, style: label, color: tint)
                }
            }
            aside
            if open {
                Column(gap: sm) { children }
            }
        }
    }
}
