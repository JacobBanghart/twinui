//! Components every screen of the crate can use: a piece of view written once and used by name,
//! as `Tag(words: …)`. A component used by one screen only can go in that screen!, between its
//! impl and its view.

twinui::components! {
    // A small pill: words on the theme's `accent`, in its `on` color.
    component Tag(words) {
        Text(words, style: caption, background: accent, radius: round, padding_x: sm, padding_y: xs)
    }
}
