# Spike: the view language's ergonomics

Branch `spike-dsl`, 2026-11-03. Three pains from porting nijii, each checked against the code
and the app, with what was prototyped. Everything prototyped keeps nijii's generated Kotlin and
Swift **byte-identical** (`twinui generate android|ios --app examples/nijii`, diffed before and
after each commit), so the UI and all 356 test IDs are unchanged; the Android app builds
(`twinui build android --abis x86_64`); `cargo test --workspace` passes; the Notes golden was not
reblessed (nothing it covers changed). iOS can't be compiled here (no Mac); its generated Swift is
byte-identical to before.

| | Pain | Verdict | Prototyped |
|---|---|---|---|
| 1 | A second language inside a macro | True and worse than it looked: rust-analyzer saw **nothing** inside `view { }`, and a rename in the editor silently skipped the view. Errors were good but didn't list options; the reference was check.rs. | Hover, go to definition, references, rename and completion inside the view; errors that list what's valid and guess the typo; a reference generated from the checker (7ad2010) |
| 2 | Attribute creep | True. 102 attributes on 19 elements, Card 24. But the bigger cost is that defaults are the platform's, so nijii writes everything out: all 148 Cards spell background, border and radius. | Per-element defaults and named looks in theme.toml; Row `align` made consistent (2879e91, 9ea151a, 9a5affd) |
| 3 | Plumbing that didn't compress | Partly. Spacers, short view getters and duplicated branches can shrink; store copying and translations mostly can't; cross-screen updates are rare. | Measured only |

## 1. A second language inside a macro

### Evidence

**The editor.** rust-analyzer 0.3.3105 (standalone, in ~/.cache; the toolchain's own
proc-macro server) on the whole workspace, probing `examples/nijii/src/emergency.rs` over LSP
(`docs/spikes/dsl-ergonomics/lsp_probe.py`, results in `ra-before.json` / `ra-after.json`). The
macro *does* expand in the editor (hovering `EmergencyModel` in the screen's test works), but:

| In the view | Before | After (7ad2010) |
|---|---|---|
| `Card(action: ask_to_leave` hover / go to | nothing / nothing | `fn ask_to_leave(&mut self)` + its doc / line 277 |
| `Text(timer_label` (a getter) | nothing | `fn timer_label(&self) -> String` / line 315 |
| `if show_wearing` (a field) | nothing | `show_wearing: bool` / line 35 |
| `toggle(index)` (indexed action) | nothing | `fn toggle(&mut self, index: u32)` |
| `step.title` (a row record's field) | nothing | `pub title: String` / line 53 |
| `Card` (element) | nothing | its docs and attribute list (`twinui::view::Card`) |
| `radius:` (attribute) | nothing | "Corner radius. Default 12; `round` (9999) for a circle or pill. Takes a number or a spacing/radius token." |
| `radius_xl` (theme token) | nothing | "16 points (theme.toml [radius])." |
| `ModalButton` (the screen's component) | nothing | go to its `component` line |
| rename `show_wearing` from the view | "No references found" | edits the struct, both impl uses **and the view** |
| find references of field `show_wearing` | 3 (struct, impl ×2) | 4 (+ the view) |
| find references of `fn ask_to_leave` | 1 (itself) | 3 (+ `view(on_back:)`, the back Card) |
| completion typing `Text(timer_\|` | nothing | the screen's fields and methods |
| completion typing `Card(rad\|` | nothing | Card's 24 attributes |
| completion typing `style: countd\|` / `color: on_prim\|` | nothing | theme.toml's text styles / colors |
| diagnostics on a clean file | none | none (no false positives from the new expansion) |

The "before" rename row is a real hazard: renaming a field or method in the editor updated the
Rust and left the view naming the old one; the build then failed in the macro. The cause was in
rust.rs: everything the macro emits is spelled with the *declaration's* identifiers
(`checker.bindable()`, the impl's methods), so no token in the expansion came from the view, and
rust-analyzer had nothing to map a view position to.

A second hole: on any view error the macro emitted only `compile_error!`, so the whole screen
(struct, impl) disappeared from the editor until the view was fixed: no hover or completion in
the screen's Rust either. Now the struct, records and impl are still emitted for the editor.

**Errors.** The DSL's errors are good and the editor shows them at the right span (the probe's
typo produced `` `if` takes a bool field or `fn show_waering(&self) -> bool` `` at 457:19). What
was missing: an unknown attribute said only `Card has no argument `paddin``; an unknown element
listed the elements but didn't guess; a missing bool didn't name the bool fields.

**Reference documentation.** The README's element table names 8 of Card's 24 attributes and 6
of Text's 10 (a few more are in its prose). The complete list was the `match` in `check.rs::element()`: 19 arms, each asking `Args`
for attributes by string. Some kinds were only visible there: `opacity:`, `lines:` and
`tracking:` accept a spacing token (`opacity: lg` is 16); Image's and Photo's `decorative:` silently
reads anything but `true` as false, where Icon's errors; Canvas's `label:` takes only a literal
while Icon's takes `t("…")`.

Other learnability gaps found, not addressed:
- `src/components.rs` isn't in the crate's module tree (the macro reads the file), so the editor
  treats it as a loose file: no analysis at all, and uses of shared components can't jump there.
- `t("ns:key")` keys are strings checked at runtime by the app's translator; a typo shows the key.

### What's prototyped (7ad2010)

- **An editor-only expansion** (`rust::view_refs`, under `#[cfg(rust_analyzer)]`, so the compiler
  never sees it and builds are unchanged): a use of every name the view writes, spanned where it's
  written. Fields as `&state.field`, methods as `Screen::method`, row fields as
  `|row: &Step| &row.title`, elements and attributes as `::twinui::view::Card::radius`, tokens as
  consts carrying their values as docs, local components as `fn` items at their declaration.
  - Names that don't resolve are used the same way (`&state.tim`, `Card::rad`). rust-analyzer
    completes inside a macro by expanding it again with a placeholder at the cursor and comparing
    the two expansions, so the editor part comes first and has the same shape whether the
    screen checks or not.
  - The checker notes each name as it resolves it (`ViewRef`); that was ~60 lines in check.rs.
- **`twinui::view`** (`crates/twinui/src/view.rs`): a unit struct per element, a const per
  attribute, with docs. Generated, together with `docs/reference/elements.md`, from
  `twinui_dsl::vocabulary()` (each element's attributes as the checker actually asks for them,
  found by checking each element bare) plus the words in `reference.rs`. A test fails if an
  attribute has no words, words describe an attribute the checker doesn't take, or either
  generated file is stale (`TWINUI_BLESS=1`).
- **Errors that say what there is.** `Card has no argument `paddin`; did you mean `padding`?
  (Card takes: id, spacing, padding, …)`; `unknown element `Colum`; did you mean `Column`?`;
  `` `if`: no bool field or method `shwn`; did you mean `shown`? (available: …) ``. An unknown
  element's children are still checked. Tests in errors.rs and editor.rs.

Limits found:
- Completion *in the middle of an existing, valid name* gives junk (the two expansions differ in
  shape at that point). Typing a new name, the usual case, works.
- Completion offers all fields and methods, not just those of the right type.
- Go to definition on a theme token lands on the macro call (theme.toml isn't Rust); hover is
  what's useful there.
- It relies on rust-analyzer behaviour (the `rust_analyzer` cfg, speculative expansion). The probe
  script can run in CI to catch a change.

### Options considered

| Option | For | Against |
|---|---|---|
| Keep the macro language, give the editor a shadow expansion (done) | Cheap (≈300 lines), no syntax change, no build cost | Depends on rust-analyzer details; no formatting (rustfmt skips macro bodies) |
| A language server for the view (tower-lsp, reusing the checker) | Full control: type-filtered completion, theme.toml go-to, formatting | A second server next to rust-analyzer in every editor; weeks of work |
| Views as plain Rust (builder calls, read by a build step) | Everything for free: rustfmt, completion, types | The CLI would have to run app code to get the tree; loses compile-time-only checking; a rewrite |

### Recommendation

Keep the language and ship the prototype: the editor experience goes from "plain text" to
roughly what Rust gives, for little code. Then: put components.rs in the module tree (`mod
components;`, with `components!` emitting the same editor items), and check translation keys at
compile time against the app's locale files (nijii's build.rs already reads them). Make the
generated reference the documentation, and cut the README's table down to a pointer.

**Cost:** done (7ad2010, ≈300 lines plus the generated files). **Migration:** none.

## 2. Attribute creep

### Evidence

Every element's attributes as the checker takes them (`twinui_dsl::vocabulary()`), with uses in
nijii / nijii-home / notes before this spike (counted from the source; component uses aren't
expanded):

| element (uses) | attributes (uses) | unused anywhere |
|---|---|---|
| Column (74/13/1) | spacing 74/13/1, padding 16/3/1, align 5/1/0, background 12/2/0 |  |
| Row (84/21/5) | spacing 84/21/5, align 21/5/0 | (justify: new) |
| Stack (4/2/0) | align 4/2/0, fill 2/0/0 |  |
| Flow (4/0/0) | spacing 4/0/0 |  |
| Scroll (15/3/0) | spacing 15/3/0, padding 10/3/0, padding_x 5/0/0, padding_y 5/0/0, background 15/3/0, scrolled 1/0/0 | align |
| Card (148/24/1) | spacing 107/12/0, padding 95/18/0, radius 148/24/1, action 77/14/1, background 148/24/1, border 148/24/1, border_width 25/3/0, border_style 2/0/0, progress 1/0/0, progress_color 1/0/0, shadow 6/1/1, rigid 26/4/0, align 34/3/0, padding_x 53/6/0, padding_y 53/6/0, size 28/6/0, width 6/0/0, min_width 1/0/0, height 6/0/0, opacity 1/0/0, label 1/0/0, dimmed 2/0/0, enabled 2/0/0 |  |
| Modal (5/0/0) | shown 5, on_dismiss 5, scrim 4, max_width 4, padding 4, dismiss_outside 4 |  |
| Text (218/35/10) | style 218/35/8, color 211/32/3, weight 37/5/0, upper 9/2/3, lines 20/8/1, tracking 8/2/0, align 23/2/0, italic 4/0/0, strike 1/0/0 |  |
| TextField (18/0/1) | placeholder 18/0/1, on_submit 0/0/1, style 8, background 15, border 15, radius 9, height 15, padding_x 10, capitalize 11, keyboard 7, on_change 8, lines 6 | color, placeholder_color (set by theme.toml's [field]) |
| Button (0/0/9) | action 0/0/9, style 0/0/8, label 0/0/1 |  |
| Toggle, List, Canvas | notes only |  |
| Image (1/0/1) | asset, decorative, label, size, shape |  |
| Photo (4/0/0) | decorative 4, size 4, shape 3 | label |
| Icon (64/16/1) | size 64/16/1, color 64/16/1, decorative 57/12/1, label 7/4/0 |  |
| Progress (2/0/0) | height, radius, color, track (2 each) |  |
| Spacer (153/39/1) | size 150/39/0 |  |
| Divider (7/3/0) | color 7/3/0, thickness 1/0/0 |  |

102 attributes; 33 used once or twice. Every one is in `docs/reference/elements.md` now.

What the table hides:

- **Defaults are the platform's, so the app writes its own every time.** Background, border and
  radius on all 148 nijii Cards; a style on all 218 Texts and a color on 211; `spacing: 0` on 42 of
  74 Columns, 87 of 148 Cards. `radius: radius_lg` (56 Cards) is the built-in default, written
  out anyway because nothing says what the default is.
- **Card is the escape hatch.** Of 148: 77 are buttons (`action:`), 20 are invisible tap targets
  (`background: clear, border: clear`), 28 are fixed squares (badges, circles, the switch knob,
  step dots), 64 have the same color for border and background (a fill). Seven are
  `Card(…) { Spacer(size: 0) }`, a box with nothing in it.
- **Looks don't repeat much.** 148 Cards make 104 distinct sets of style attributes; 86 appear
  once. Naming looks helps the repeated chrome (dialogs, tap targets, badges), not the long tail.
- **The same word means different things.**
  - `align`: across on Column, Scroll and Card (`center` centres horizontally); on Row, `top` was
    across but `center` was *along* the row (children at natural width, centred horizontally,
    while rows already centre vertically). That cost nijii a bug: Profile's date-of-birth row
    had `align: center` meaning "line up with the label", which centred the field (982179e).
    On Stack it's two-dimensional; on Text it's text alignment.
  - `size`: a fixed square (Card), points (Icon), width and height (Image, Photo), a gap (Spacer).
  - `style`: a type style (Text: platform or theme), a theme text style that also switches the
    field to the app's drawing (TextField), a button kind (Button).
  - `padding`: inside (Column, Card, Scroll), around the content outside it (Modal);
    `padding_x/y` exist on Card and Scroll only, `padding_x` alone on TextField.
  - `label`: words or a binding (Card), words (Button, Icon, Image, Photo), a literal (Canvas).
  - Value kinds are loose: `opacity`, `lines` and `tracking` take length tokens.
- **Gaps that turned into attributes:** `scrim`, `max_width`, `padding`, `dismiss_outside` were
  added to Modal for nijii's dialogs and are written identically on all four uses; `progress` +
  `progress_color` (once), `border_style: dashed` (twice), `min_width` (once), `opacity` (once).
  `enabled`/`dimmed` exist on Card, but a Button can't be disabled.
- **Values can't be conditional,** so branches are duplicated to change one color: about a dozen
  `if/else` pairs in nijii's views have the same elements on both sides (the emergency timer
  card, 9 lines twice; Places' cards; Icons by state; the Chip and Switch components), ≈40
  lines.

### Options

1. **Defaults per element in theme.toml** (`[defaults.Card] background = "card"`), generalising
   the existing `[field]`. Removes the "say it every time" cost where it's largest.
2. **Named looks** (`[look.dialog_card]` + `look: dialog_card`): a bag of attributes; what the view
   writes wins. Fixes the repeated chrome (Modal's four attributes become one).
3. **One alignment vocabulary:** `align` is always across (Column: start/center/end, Row:
   top/center/bottom), a new `justify` is always along.
4. **A shared modifier set** on every element, implemented once (a wrapper like `Tagged`, a
   Compose `Modifier` chain / SwiftUI modifiers): padding (+ `_x`, `_y`, `_top`, `_bottom`),
   background, border (+ width, style), radius, width/height/size/min/max, opacity, shadow,
   action/enabled/dimmed/label, id, look. Card becomes a Column with modifiers; a childless `Box`
   replaces the `Card { Spacer(size: 0) }` fillers; Modal's padding becomes `max_width` + margin.
5. **Typed values:** lengths vs plain numbers, one flag reader for every bool, `label` taking a
   binding everywhere.
6. **Conditional values:** `background: if expired { error } else { primary_700 }` (a getter the
   macro writes, as `role == "family"` already is).

### What's prototyped

- **Defaults and looks** (2879e91): `theme.toml` takes `[defaults.<Element>]` and `[look.<name>]`;
  any element takes `look:`. The checker merges them into the node before checking it (written,
  then the look, then the defaults, then `[field]` for a TextField), so a look is *exactly* its
  attributes written out (a test asserts identical Kotlin), errors still point somewhere useful
  (`no look `dialg` in theme.toml; did you mean `dialog`?`; `Text has no argument `scrim` (it
  comes from theme.toml)`), and the emitters didn't change. Hovering a look shows its
  attributes.
- **Row:** `align: top|center` is across; `justify: center` is the old `align: center`. A Row
  written `align: center` is an error naming `justify`, so nothing changes meaning silently. 23
  rows in nijii and nijii-home moved over (`sed`).
- **nijii's defaults** (9ea151a): `[defaults.Card] background = "card", border = "border", radius =
  "radius_lg"`, `[defaults.Column] spacing = 0`, `[defaults.Text] style = "body"`. A script removed
  the 210 attributes that said exactly that. Chosen so no element needed an attribute *added*;
  `Card spacing = 0` (87 removed, 41 forced), `Text color = "text"` (82 removed; the 7 emoji Texts
  would change color in the generated code, invisibly) were left out for that reason.
- **The emergency screen by looks** (9a5affd): 11 looks (`tap`, `dialog`, `dialog_card`,
  `dialog_title`, `dialog_message`, `dialog_button`, `timer`, `big_action`, `tile`, `badge`,
  `panel`). A dialog before and after:

```rust
// before
Modal(shown: modal_leave, on_dismiss: dismiss, scrim: overlay, max_width: 340, padding: xl,
      dismiss_outside: false) {
    Card(radius: radius_xl, background: card, border: card, padding: xl, spacing: md, align: center) {
        Text(t("emergency:modal.leave.title"), style: title, color: text, align: center)
        Text(t("emergency:modal.leave.message"), style: modal_text, color: text_secondary, align: center)
        Row(spacing: md) {
            Card(action: dismiss, id: "emergency-modal-leave-stay", radius: radius_md, background: clear,
                 border: border, padding_x: lg, padding_y: md, spacing: 0, align: center) {
// after
Modal(shown: modal_leave, on_dismiss: dismiss, look: dialog) {
    Card(look: dialog_card) {
        Text(t("emergency:modal.leave.title"), look: dialog_title)
        Text(t("emergency:modal.leave.message"), look: dialog_message)
        Row(spacing: md) {
            Card(action: dismiss, id: "emergency-modal-leave-stay", look: dialog_button, background: clear) {
```

| | before | defaults | + looks |
|---|---|---|---|
| emergency.rs view: lines | 242 | 240 | 225 |
| its attributes | 446 | 417 | 323 |
| its Cards' attributes (28 Cards) | 200 | 175 | 109 |
| its characters | 16,150 | 15,587 | 13,842 |
| nijii's views: attributes (all files) | 2,927 | | 2,623 (−10%) |
| nijii's Cards: attributes | 1,045 | | 847 (−19%) |
| nijii src lines / theme.toml lines | 4,456 / 143 | | 4,432 / 228 |

The honest count: lines barely move (−24 in src) and theme.toml grew by 85, so the app's total
is up ~60 lines. What changes is what a line says: a dialog reads as "a dialog" rather than as
six numbers to compare with the other three dialogs, and a change to the dialogs' look is one
edit. Lines would drop if the looks were used app-wide (the transparent tap target alone is 20
Cards) and with the Card-spacing default.

### Recommendation

Ship defaults, looks and the Row change (done). Then the modifier set (option 4), because most of
the creep is Card being the only thing that can have a background, a border, a size or an
action; with modifiers, Card stops growing and `Box`/childless elements replace the fillers. Do
it with `scripts/ui-diff` rather than byte-identity, since the generated code changes shape. Then
typed values (5, small) and conditional values (6). Make `[field]` an alias for
`[defaults.TextField]`.

**Cost:** defaults/looks/Row done (≈150 lines in the checker and theme). Modifiers: an estimated
1–2 weeks (both emitters, Card re-expressed, visual diff of all nijii states). **Migration:**
defaults and looks are additive; the Row change is breaking but loud, mechanical (23 rows).

## 3. Plumbing that didn't compress

### Evidence

nijii's `src` by line kind (heuristic, `docs/spikes/dsl-ergonomics/loc.py`, before this spike):

| kind | lines |
|---|---|
| **view language** | **1,829** |
| elements (first line of each) | 648 |
| closing braces / `else` | 496 |
| attribute lines wrapped onto the next line | 229 (205 after the defaults) |
| `Spacer` | 147 |
| component uses | 126 |
| `if` / `for` | 90 |
| comments, component and view headers | 93 |
| **Rust** | **2,322** |
| actions longer than a line (the behaviour) | ≈1,056 |
| `&self` getters for the view: 109 short ones (≈230 lines) and 23 longer (165) | ≈395 |
| state and record field declarations | 170 |
| copying between forms and nijii-core's store rows | 64 |
| comments and docs | 174 |
| translation lookups `tr(…)` / `trv(…)` in Rust | 101 |
| analytics calls | 66 |
| imports | 62 |
| navigation and dialogs | 44 |
| `XModel::shared().update(…)` | 11 |
| blank | 316 |

By category, what a better language could do:

- **Spacers (147).** Where they sit among their siblings: 18 first and 28 last (they're padding:
  a `padding_top`/`padding_bottom` modifier takes them), 77 between siblings in 40 containers, of
  which only 14 containers (16 Spacers) are uniform and could be `spacing:`; the other 61 are
  nijii's rhythm (label xs field md next) and would stay, ideally inside components (FormField
  already does this). 7 are fillers in empty Cards (a childless `Box`). Reachable: ≈70 of 147.
- **Getters that exist for the view (≈230 lines of short ones).** 20 test one field
  (`self.editing.is_some()`), 10 are one translation, 52 other one-liners. Letting the view hold
  small Rust expressions (`if !contacts.is_empty()`, `Text(if editing.is_some() { t("common:update") }
  else { t("common:add") })`), which the macro turns into getters as it already does for
  `role == "family"`, would absorb most. The editor expansion above is what makes this safe to
  write: the expression would be ordinary Rust to rust-analyzer. Open question for the owner, since
  it moves logic into the view.
- **Translations (101 lines).** Mostly words with variables or chosen in Rust (counts, names).
  `t("common:nContacts", count: contacts.len())` in the view would take the one-translation getters
  (30 lines); the rest stay.
- **Duplicated branches (≈40 lines)**: conditional values (pain 2, option 6).
- **Store copying (64) and field declarations (170).** Copying nijii-core's rows (with their
  `Option`s) into form records and back. twinui can't know nijii-core's types; `From` impls
  in the app would tidy it but not shrink it. Leave.
- **Cross-screen updates (11 lines).** Not a pain in practice: all 10 outside a test are a
  screen updating *itself* from a callback (a dialog's button, a picker's or date's result),
  which is the async spike's lane. State crosses screens through nijii-core's store, each screen
  re-reading it in `on_appear`.
- **Closing braces (496)** are the cost of nesting; nothing to do short of a different syntax.

### Recommendation

Padding modifiers and a childless `Box` (with pain 2's modifier set) for the Spacers; view
expressions for the getters if the owner wants logic in views; translation arguments in `t()`.
Together ≈300 lines of nijii's 4,400, about the size of what the original estimate hoped the
bindings would take. The rest is nijii's behaviour, which is where it should be.

**Cost:** comes with the modifier set; view expressions ≈1 week (checker, three emitters, editor
part); `t()` arguments ≈2 days.

## Open questions for the owner

1. **rust-analyzer only?** The editor part targets rust-analyzer (its `cfg`, its completion
   mechanics). Fine to ship, and to run the probe script in CI so an RA change is noticed?
2. **How much should theme.toml decide?** With defaults, `Card(padding: 13)` no longer shows its
   background, border or radius in the view. Acceptable for nijii, and should more defaults
   follow (Card spacing 0, Text color)?
3. **`look:` takes one look.** Composable looks (`look: [tile, warning]`) or looks per element
   (`[look.Card.dialog]`), or keep it simple?
4. **Row `align: center`** is an error for now; once apps have moved, should it become a legal
   no-op (center across is the default)?
5. **Expressions in the view** (`if !contacts.is_empty()`): wanted, or should views stay
   names-only and logic stay in the impl?
6. **Card's future:** split it into a modifier set plus `Box` (and keep Card as a look), or keep
   adding attributes to Card?
7. **components.rs:** make it a module (`mod components;`) so the editor sees it?
8. Replace the README's element table with a link to `docs/reference/elements.md`?

## Files

- `crates/twinui-dsl/src/check.rs`: `ViewRef` (names noted as resolved), `Args` vocabulary and
  error guesses, `vocabulary()`, `with_theme()` (looks and defaults), Row `justify`.
- `crates/twinui-dsl/src/rust.rs`: `view_refs()`, `editor()`. `src/lib.rs`: `expand_screen()`
  (the macro's entry). `src/reference.rs`: the words. `src/theme.rs`: `[defaults]`, `[look]`.
- Generated: `crates/twinui/src/view.rs`, `docs/reference/elements.md`.
- Tests: `crates/twinui-dsl/tests/editor.rs`, `reference.rs`, new cases in `errors.rs`.
- Evidence: `docs/spikes/dsl-ergonomics/` (the LSP probe and its results before and after, the
  attribute inventory and line classifier).
