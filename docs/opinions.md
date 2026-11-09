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
  the width it's centered in; `fill: false` turns either off. An Icon's or a picture's `size:` is
  what's drawn, and what fills is the box around it, the symbol or picture at its start as a
  Text's words are (centered only in a `frame:`). `fill: true` beside a fixed `width:`
  and `fill:` on a Flow's child are errors, in an `if` or a `for` in the Flow too, whether the view
  says it or a look or default does; twinui's own `card` look is the one exception, since asking
  for a Card doesn't say `fill:`. The old `rigid` is an error that says all this. (D9d)
- **An attribute means the same on both platforms, or it's an error.** What one platform would
  drop or do differently doesn't compile: `color:`, `placeholder_color:` and `padding:` on the
  platform's own TextField; `enabled:` without an `action:`, or around something that takes taps of
  its own, which iOS would stop and Android not; a Native's argument it can't pass. (`id:` on a
  `for` goes on each row, on both.)
- **A moment says where it is.** A DatePicker of an `i64` (a moment, ms since the Unix epoch) is
  an error without `zone: local` or `zone: utc`: the same moment is another day and time in each,
  and the phone's zone changes as it travels. A `twinui::Date` or `twinui::Time` is in no zone,
  so `zone:` on one is an error too. A Slider whose `step:` doesn't go evenly into its range is an
  error, since Material spreads its ticks from end to end and iOS steps from `min:`.
- **A literal Android would throw on is an error.** A negative `margin:`, `padding:` or size,
  `lines:` under 1, `opacity:` past 1, a number past 1,000,000, a Scroll in a Scroll or a List. A
  number Rust computes can't be checked here, so the generated Compose keeps it in range. A Modal
  is a window of its own, so a Scroll or List in one starts again.
- **A Modal is over the screen.** It obeys the `if`s around it on both platforms, and it isn't in
  a `for` or a List row: that's an error, since iOS's overlay has no row. (D9j)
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
  its `[colors]` roles say what each is for (`surface`, `text_secondary`, `accent`), and a view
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
  for display text that has to fit, never turn it off: `max_scale` is more than 1. (D11a, D11i)
- **The app holds only Rust, unless it opts in.** `Native("Name", …)` is the one sanctioned exit:
  the app writes that piece once per platform in its own `android/kotlin/` and `ios/`, and its
  state stays in Rust. A screen says so where it's used, and nothing but a `Native` reaches what's
  there: the entry points and the manifest are generated, so a file a view doesn't lead to is
  never run. Those directories are that piece's code, so a helper beside a view ships with it. A
  Native that's missing on a platform is an error. A capability brings its own Kotlin and Swift,
  which the app asks for by depending on it (docs/versioning.md). (C2)
- **A view holds one expression.** Any single Rust expression goes in a view, compiled into a
  hidden method so rustc checks it; a closure, block or statement is an error that says to move it
  into a `fn`, `t()` arguments included, and inside a macro's arguments too (a `matches!` guard, a
  `vec!`'s length). (D10a)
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
  time, and a `t()` or `t!` in a crate with no `[i18n]` is an error that says to add it: with
  nothing to check against, the key would show as itself. A key made at run time
  (`i18n::format(&format!(…))`) is the one thing that isn't checked. (D13)
- **Looks live in the theme.** Per-element defaults and named looks come from theme.toml, and a
  view may leave them out. With several looks, later ones win, and an attribute written on the
  element beats every look. (D3, D4)
- **Names can't clash with the generated code.** What the view exports is compared as UniFFI
  writes it, so `item_1` beside `item1` is an error. `close`, `destroy`, `to_string`, `hash_code`,
  `notify`, `notify_all`, `wait`, `get_class` and `finalize` belong to UniFFI's objects and the
  JVM's; `new`, `observe`, `update`, `with_state` and `shared` to the model; `model` and `pending`
  to its stores. A field, method or theme token that's a Kotlin or Swift keyword is an error too,
  when the view uses it; a raw identifier is its plain name (`r#type` is `type`). A row's item and
  index are written around what's taken (`for store in stores` is `store_`), and `__twinui_` names
  are twinui's own. A `with_foreign` method named with a Swift keyword (`open`) is an error when
  the CLI generates either platform, since UniFFI's C header can't hold it and only Xcode would
  say so. (M4)
- **A component's parameter is replaced wherever it's read,** or it's an error: after `..`, in a
  format string's capture, in a call. An argument an expression can't read (a `t()`, an action),
  and a parameter left out where nothing can go instead, say so.
- **What an app keeps stays on the phone unless it says otherwise.** A generated Android app has
  Auto Backup off and excludes everything from a transfer to a new phone. A generated iOS app
  excludes its Documents and Application Support from backups at every launch, before anything is
  written (`isExcludedFromBackup`). `backup = true` in `[app]` opts in to all of it. An app can't
  promise its data stays on the device if the platform copies it by default.
- **A pin holds on the whole connection.** A pinned host, by name or address, is reached over
  verified TLS or not at all: a pin matches only certificates a signed path from the leaf reaches,
  `http:` to a pinned host is an error, and a request that starts on `https:` never follows a
  redirect to `http:`. Cleartext a capability needs comes with the feature that needs it, not with
  the capability.
- **A picture from the web comes over https:.** `Image(url:)` loads an https: address and nothing
  else, on both platforms, whatever the platform's cleartext rules: an http: address is its
  failure, and a redirect off https: isn't followed. A picture fixed in the code is an `asset:`,
  so a literal `url:` is an error. It goes through the platform's client, so the app's pins hold
  for it as for twinui-http's requests.
- **A screen says what opens it.** A screen that needs to know what to show takes route
  parameters (`#[param]` fields), and opening it without them doesn't compile: it has no `ROUTE`,
  and its route struct is checked like any struct literal. The parameters are what the platform
  saves of the navigation, so a screen that loads from them comes back by itself after the OS ends
  the app. Tabs are a screen's whole view (`Tabs { Tab(…) }`), not twinui.toml: their titles are
  words a view checks (`t()`), their badges the state's values, and their screens names rustc
  resolves, so a misspelled tab is a compile error in the editor, not a CLI error later.
- **twinui.toml says what it means.** A key `[http]` doesn't have is an error, as is an `id` that
  isn't an app id: a misspelled `[[http.pin]]` is an app that thinks it's pinned and isn't.
- **A type name is exported once.** Two crates exporting the same type name is an error,
  because iOS compiles every crate's bindings into one module.
