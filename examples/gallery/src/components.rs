//! A shared component (src/components.rs, read by screen! and the CLI), with an optional
//! parameter left out in one use and given in another.

twinui::components! {
    component Caption(words, lines?) {
        Text(words, style: label, color: muted, upper: true, lines: lines)
    }
}
