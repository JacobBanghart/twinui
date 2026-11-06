# twinui's opinions

Rules twinui enforces on purpose. Each one is an error, when the crate compiles or when the CLI
generates the app, rather than a warning or a silent fallback, because an app that builds should
mean what it says. When an opinion changes, change
it here first.

- **One spelling per meaning.** On a Row, `align` is across the row and `justify` is along it.
  The old `align: center` on a Row is an error that names `justify: center`; it will not become a
  no-op. (D5) `Stack` is an error that names `Box`, `spacing` one that names `gap`, and a Card's
  `size:` one that names `frame:` (`size:` is an Icon's, an Image's, a Photo's and a Spacer's).
  (D9e, D9h)
- **Code lives where the editor can see it.** A screen's components go in a real module
  (`mod components;`), not a loose file the macro reads; a loose `src/components.rs` is an error
  that names the line to add. (D6)
- **One box model.** Every element has the same box, in one order from the outside in: margin,
  size, shadow, the fill, border and clip on one `radius`, padding, content. There's no chained
  `.padding()` and no ordering to get right: Compose and SwiftUI read their modifier chains in
  opposite directions, so an order written in a view would mean something else on one of them.
  Each emitter writes the box once, whatever the element. The platform's own Button and Toggle
  take the size and margin parts, and asking one for a `background:` is an error: chrome on a
  control is a tappable Text. (D9a, D9b)
- **What fills says so.** Nothing fills because of where it sits: an element keeps its natural
  size unless it says `fill: true`, which is the width of a Column and a share of a Row. What has
  no size of its own takes the space it's given, and what's centered along its own width takes
  the width it's centered in; `fill: false` turns either off. `fill: true` beside a fixed `width:`
  and `fill:` on a Flow's child are errors, and the old `rigid` is an error that says all this.
  (D9d)
- **Shared names are reserved.** `margin`, `action`, `label` and the rest mean one thing on every
  element, so a use of a component can set them on its root: `Detail(value: x, margin_top: md)`.
  A component's parameter named like one is an error, not a meaning that depends on the
  component. (D9c)
- **Chrome is written once.** What repeats around content (a section card, a dialog) is a
  component that takes children, not a copy: its body says `children` where they go, and a
  parameter written alone is a named slot. A use means what it shows, so children given to a
  component with no slot, a slot left empty that isn't marked optional (`children?`), an
  unknown slot, one filled twice, or one placed twice in the body are errors, never dropped or
  duplicated. A component with children is generated as a function, as a hand-written
  Compose or SwiftUI app would write it. (D9j)
- **Views name roles, not raw colors.** theme.toml's `[palette]` holds the brand's raw values;
  its `[colors]` roles say what each is for (`surface`, `text_secondary`, `timer`), and a view
  names only roles or looks. A palette name in a view is an error that names the roles of that
  color, or says to add one, so re-theming an app is editing theme.toml, not its views. Looks and
  defaults, which live in theme.toml, may name the palette. (D11g)
- **Say nothing, get the app's theme, not the platform's.** What a view leaves out comes from
  the app's roles: a Card (a Column in twinui's `card` look, D9f) is `surface` edged in `border`, a Text is `text` (or the `on` role of
  the fill it sits on), a Text with no style is `body`. The roles also become Material's color
  scheme and iOS's tint, so native controls wear the app's colors. A Card that names its own
  fill has no edge unless it names one. The wallpaper's colors (Material You) stay out once a
  theme sets colors, unless it opts in with `[platform] dynamic_color = true`. (D11b, D11d–f)
- **Text follows the user's text size**, on both platforms; a style may cap it (`max_scale`),
  for display text that has to fit, never turn it off. (D11a, D11i)
- **The app holds only Rust, unless it opts in.** `Native("Name", …)` is the one sanctioned exit:
  the app writes that piece once per platform in its own `android/` and `ios/`, and its state
  stays in Rust. A screen says so where it's used, nothing else adds Kotlin or Swift to an app, and
  a Native that's missing on a platform is an error. (C2)
- **A view holds one expression.** Any single Rust expression goes in a view, compiled into a
  hidden method so rustc checks it; a closure, block or statement is an error that says to move it
  into a `fn`, `t()` arguments included. (D10a)
- **A panic is a crash, with its line.** A view expression, a getter or an action that panics
  logs the screen, the code and its view line, then the app crashes, in debug and release alike;
  no fallback value hides it. (D10b) A task's work is the one exception: it's off the UI thread
  and may fail like any request, so a panic there ends that task, and in a `Loadable` it's the
  load's `error` (A3).
- **An action changes `self`.** From inside one of a screen's own actions (or reads), `update`,
  `with_state` or a getter of that screen's model would wait for a lock the thread already holds:
  each is a panic that says so, never a deadlock. (A4)
- **A translation is checked when the crate builds.** A key that isn't in the catalog, a
  misspelled placeholder, a plural without `count` are compile errors, not missing words at run
  time. (D13)
- **Looks live in the theme.** Per-element defaults and named looks come from theme.toml, and a
  view may leave them out. With several looks, later ones win, and an attribute written on the
  element beats every look. (D3, D4)
- **Action names can't clash with the generated code.** `close`, `destroy`, `to_string` and
  `hash_code` are errors, because UniFFI's Kotlin and Swift objects already use them.
- **What an app keeps stays on the phone unless it says otherwise.** A generated Android app has
  Auto Backup off and excludes everything from a transfer to a new phone; `backup = true` in
  `[app]` opts in, to both. An app can't promise its data stays on the device if the platform
  copies it by default.
- **A pin holds on the whole connection.** A pinned host, by name or address, is reached over
  verified TLS or not at all: a pin matches only certificates a signed path from the leaf reaches,
  `http:` to a pinned host is an error, and a request that starts on `https:` never follows a
  redirect to `http:`. Cleartext a capability needs comes with the feature that needs it, not with
  the capability.
- **twinui.toml says what it means.** A key `[http]` doesn't have is an error, as is an `id` that
  isn't an app id: a misspelled `[[http.pin]]` is an app that thinks it's pinned and isn't.
- **A type name is exported once.** Two crates exporting the same type name is an error,
  because iOS compiles every crate's bindings into one module.
