# twinui's opinions

Rules twinui enforces on purpose. Each one is a compile error rather than a warning or a silent
fallback, because an app that builds should mean what it says. When an opinion changes, change
it here first.

- **One spelling per meaning.** On a Row, `align` is across the row and `justify` is along it.
  The old `align: center` on a Row is an error that names `justify: center`; it will not become a
  no-op. (D5)
- **Code lives where the editor can see it.** A screen's components go in a real module
  (`mod components;`), not a loose file the macro reads; a loose `src/components.rs` is an error
  that names the line to add. (D6)
- **Chrome is written once.** What repeats around content (a section card, a dialog) is a
  component that takes children, not a copy: its body says `children` where they go, and a
  parameter written alone is a named slot. A use means what it shows, so children given to a
  component with no slot, a slot left empty that isn't marked optional (`children?`), an
  unknown slot, one filled twice, or one placed twice in the body are errors, never dropped or
  duplicated. A component with children is generated as a function, as a hand-written
  Compose or SwiftUI app would write it. (D9j)
- **Looks live in the theme.** Per-element defaults and named looks come from theme.toml, and a
  view may leave them out. With several looks, later ones win, and an attribute written on the
  element beats every look. (D3, D4)
- **Action names can't clash with the generated code.** `close`, `destroy`, `to_string` and
  `hash_code` are errors, because UniFFI's Kotlin and Swift objects already use them.
- **A type name is exported once.** Two crates exporting the same type name is an error,
  because iOS compiles every crate's bindings into one module.
