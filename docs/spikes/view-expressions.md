# Spike: Rust expressions in the view

Branch `spike-expr` (from `spike-dsl`), 2026-11-03. The question: what does it cost in checking
to let a view say `if !contacts.is_empty()` or `Text(name.len())` instead of naming a getter?
Evidence is in `docs/spikes/view-expressions/`.

**Answer.** Compile each expression into a hidden method of the state, with its return type set
by the element that reads it. That is strategy (a), plus the element-typed refinement described
below. It's built and works end to end.

- The checker still resolves every name an expression reads, and reports typos in its own words.
- rustc checks the types, at the view's own tokens.
- Change tracking needs no new design: the existing before/after snapshot already compares
  every value the view reads.

What gets harder:

- Type errors come from rustc, in a second pass after the checker passes.
- Rust formats the text, so an expression can show a number differently from a bound field.
- A panic in an expression takes down the action that changed the state, and every action after
  it on that screen.

On nijii: 32 of the 97 view getters and 10 of the 21 view-only row fields became expressions,
for −81 lines.

| | |
|---|---|
| Chosen | (a): hidden Rust methods, typed by the element (`bool` for `if`, String for Text). Built. |
| Checker can no longer say | what type an expression is, or whether it can panic. It still says which names exist. |
| Errors | Names: the checker's (`no field `dominant_hnd` on Emergency; did you mean `dominant_hand`?`). Types: rustc's, at the expression (E0308, E0599, and E0277 with twinui's wording). |
| Change tracking | Unchanged mechanism (values compared after each action). Cost: each expression runs twice per action; a 1,000-row screen with 5 row expressions goes from 0.52 to 0.98 ms per action. |
| Rows | A row expression is a `Vec` of its value per row, read at the row's index. |
| Semantics | One semantics (Rust's) on both platforms; (b) would have three (`"José".len()` is 5 / 4 / 4). |
| Editor | Hover, go to definition, rename and completion work inside expressions (rust-analyzer probe). |
| New runtime failure | A panicking expression wedges the screen: the action's change lands, the stores aren't told, and every later action panics too. |
| Proof | `cargo test --workspace` (79 pass); `twinui generate android` and `generate ios`; `twinui build android --abis x86_64` builds the APK. |

## 1. nijii's getters by the expression they'd need

nijii's screens have 104 `fn x(&self) -> T` methods. Seven are helpers no view reads
(`viewed`, `input`, `direction`, `edits`, …). The other 97, classified by the most demanding
thing the expression would need (`getters.tsv`, one row each):

| Needs | Getters | Example | Moved in the prototype |
|---|---|---|---|
| `is_empty` / `len` on fields, with `!`, `&&`, `\|\|` | 16 | `!self.photo.is_empty() && !self.saving` | 15 |
| Negation of another getter | 2 | `!self.complete()` | 2 |
| Comparison (with a const, a literal, or `iter().any`) | 7 | `self.modal == FOUND` | 6 |
| Option on a field (`is_some`, `unwrap_or_default`) | 7 | `self.editing.is_some()` | 4 |
| Option through a nested record (closures) | 7 | `self.profile.as_ref().is_some_and(\|p\| p.dob…)` | 0 |
| A method call on the model | 16 | `self.direction().is_some()`, `self.viewed().map(…)` | 4 |
| `format!` | 1 | `format!("{}/{}", done, total)` | 1 |
| Arithmetic | 2 | progress `checked as f64 / len as f64` | 0 |
| Translation (`tr`/`trv`, often with an `if`) | 29 | `tr("common", if editing { "update" } else { "add" })` | 0 |
| An app or library function, or a constant | 10 | `emergency::format_countdown(…)`, `"Back to Safety".into()` | 0 |
| **Total** | **97** | | **32** |

The 32 moved are all the one-line ones: `is_empty`, `is_some`, comparisons, a single
method call, and one `format!`. About 12 more could move: `Text(self.direction())`,
`self.catch_up_text("title")`, the constants, and `button_label`. Two getters didn't need an
expression at all, because the old view could already say them: `profile.no_photo` is
`if !has_photo`, and `last_seen_text` could bind the `Option<String>` field directly.

The rest should stay getters:

- the 29 translations, which want `t("key", count: …)` in the view (≈20 of them) or are real
  logic;
- the nested-Option chains, which are long and repetitive;
- arithmetic with branches;
- calls into nijii-core.

**Row-scoped values.** Rows have the same pattern, hidden in record fields that the row builder
computes for the view. There are 21 of them across 6 records:

| Kind | Fields | Moved |
|---|---|---|
| Test IDs from the index or a field (`format!("contacts-item-{index}-call")`) | 11: Step.tag, Place.tag/name_tag/edit_tag/maps_tag, ContactItem.name_id/call_id/edit_id, Category.tag, MobilityOption.tag, ContactRow.tag | 8 |
| A test of the row's own fields (`!place.address.is_empty()`) | 3: Step.has_hint, Place.has_address, Step.urgent_open (unused) | 2 |
| A test of a value the record no longer has (the risk key, the category key) | 4: Place.high/medium/low, Category.water | 0: needs a `key` field on the record first |
| Row and model state (`form.category == key`, `!places.is_empty() && !step.checked`) | 3: Category.chosen, MobilityOption.chosen, Step.show_places | 0: the prototype supports these; the records lack the key |

## 2. The strategies

- **(a)** The macro compiles each expression into a hidden getter (built).
- **(b)** A restricted language translated to Kotlin and Swift.
- **(c)** Two better variants I found:
  - (c1) is (a) with the element dictating the type; that's what was built.
  - (c2) is signals: tracked reads.

| | (a)+(c1) hidden Rust methods, typed by the element (built) | (b) restricted language → Kotlin/Swift | (c2) signals / tracked reads |
|---|---|---|---|
| Who checks types | rustc. The element sets the return type (`-> bool` for `if`; `ViewText` for Text) | twinui's checker, for a subset it defines | rustc (as (a)) |
| Checker no longer knows | an expression's type, and whether it panics; names are still resolved | nothing (it types the subset), but only for types it knows | as (a) |
| Errors | names: twinui's; types: rustc's, at the view's tokens (below) | all twinui's, any wording | as (a) |
| Change tracking | values compared after each action (the existing snapshot), correct through method calls | Compose and SwiftUI track reads themselves; exact | exact dependencies recorded at runtime |
| Cost | each expression runs twice per action, in Rust | free in Rust; inputs must be exported fields | a redesign: fields become `Signal<T>`, writes go through it |
| Rows | a `Vec` per expression, read at the index | natural: the row is already native | as (a) |
| Semantics | Rust's, on both platforms | three: Rust's in the impl, Kotlin's, Swift's | Rust's |
| Can express | any Rust; nijii: all 97 syntactically, ~44 worth it | nijii: ≈26 of 97. No model methods, closures, app functions, or consts defined outside the macro (`FOUND`) | as (a) |
| Editor | free: the expression is real Rust in the expansion | a shadow expansion per construct; completion isn't Rust's | as (a) |
| Reference | one section: "any Rust expression; the element sets the type" | a grammar, a method list and a semantics table | as (a) |
| New runtime failure | a Rust panic in the snapshot or the store's read | a Kotlin exception, or a Swift trap (overflow, index) | as (a) |

(b) loses for nijii on coverage alone. `editing.is_some()` is out of reach because
`Option<ContactEntity>` is a nijii-core type the native side never sees. `modal == FOUND` is out
because `FOUND` is a const the macro can't read, and `self.direction()` because it's a method.
(b) would have to export inputs just to test them; `contacts: Vec<ContactItem>` crosses the
boundary whole for an `is_empty`. Where (b) is better is rows, which are native already. A
hybrid that translates only `!`, `&&` and field tests of row items would avoid (a)'s per-row
lists. It would also bring back two semantics, so I'd hold it until the row cost matters.

(c2) is the only way to get exact dependencies through `self.method()`. It changes how every
action writes state, and that's not justified by what's measured below.

### Who checks, and what twinui's checker can no longer know

The view decides the type, so the checker never needs to infer one:

- `if`, `shown:`, `enabled:` and `dimmed:` produce `fn expr_…(&self) -> bool { … }`.
- Text and `id:` produce `-> String`, through `twinui::__private::view_text(&(expr))`. Its trait
  `ViewText` is implemented for String, &str, char, numbers and `Option` of those, and carries
  `#[diagnostic::on_unimplemented]` wording.

The checker resolves the expression's free names with a syn visitor that tracks closure
parameters, `let`, `match` arms and `format!` captures:

- State fields are bound by name. Copy fields come by value (`seconds_left <= 0` works),
  others by reference.
- Row items and indexes make it a row expression.
- `self.method()` and `UPPER_CASE` consts pass through to rustc.
- A bare method name, an unknown name, and a name from another list's row are reported by the
  checker.

What it can no longer know before rustc runs:

1. **The type.** "Is this a bool" is now rustc's E0308, not the checker's message. A screen
   with a checker error never reaches rustc, so type errors come in a second round after the
   name errors are fixed.
2. **Which emitter path.** Today a Text binding's type picks the formatting (`.toString()` in
   Kotlin, `String(x)` in Swift). An expression is always a String made by Rust.
3. **Attributes with several kinds of value** (`size:` takes a number or a token, `color:` a
   token, Icon a literal or a binding) don't take expressions. Each would need its own wanted
   type. Conditional colors (`background: if expired { error } else { primary_700 }`, pain 2's
   option 6) are the obvious next one.
4. **Purity and cost.** Nothing stops an expression from doing I/O, taking a lock, or being
   O(n²). It runs on every action.

### What the author sees

Deliberate mistakes in nijii (`bad-expressions.log`, `cargo build -p nijii`). The first two
come from the checker, the rest from rustc. All of them point at the view line:

| Mistake (written in the view) | Error, at |
|---|---|
| unknown field `if dominant_hnd.is_some()` | `no field `dominant_hnd` on Emergency; did you mean `dominant_hand`? (available: active, ended, …); anything else an expression names needs its path (`crate::dominant_hnd`)`, emergency.rs:430:20 under `dominant_hnd` |
| a getter named bare `if expired && seconds_left > 0` | `` `expired` is a method of Emergency: call it as `self.expired()` ``, 458:24 |
| wrong type in `if contacts.len()` | E0308 `mismatched types: expected `bool`, found `usize``, contacts.rs:353:24 under `contacts.len()`; a second label says "expected `bool` because of return type" (the hidden method's) |
| wrong type in a row `if contact.name.len()` | the same E0308, 385:52 |
| a Text of a bool `Text(editing.is_some())` | E0277 `a view can't show `bool` as text`, label "Text shows a String, &str, char, number, or an Option of one", note "make words of it…", 369:30 under the expression; plus rustc's list of implementing types and "required by a bound in `twinui::__private::view_text`" pointing into crates/twinui |
| an unknown method `editing.is_sme()` | E0599 `no method named `is_sme` found for reference `&Option<ContactEntity>``, help: `is_some`, 345:32 |
| a method that panics `Text(&name[..name.len().min(1)])` | nothing: it compiles (see below) |

The rough edges:

- The "because of return type" label refers to a method the author never wrote.
- E0277 drags in twinui's internals.
- A checker error hides the whole screen's impl from the compiler, which yields 7 spurious
  "unused import" warnings in emergency.rs. That isn't new (any checker error does it), but
  expressions make mixed error rounds more common.

### Change tracking

Today, `write()` snapshots every field and getter the view reads before and after each action.
It then tells the stores the names whose values differ. Expressions are getters, so they join
the snapshot unchanged. The tracking is correct even through `self.direction()`, which reads
`dominant_hand` and the translator: the tracking compares values and never analyses code.

| Approach | What's re-sent when field X changes | Cost | Verdict |
|---|---|---|---|
| Recompute all, compare values (built) | exactly the expressions whose value changed | every expression evaluated twice per action, plus clone and compare | Fine at nijii's sizes |
| Dependency analysis | expressions naming X; anything with `self.` re-sent always (5 of the 32 moved) | the prototype already collects free names. But knowing X changed means snapshotting X, so it saves work only when the expression costs more than cloning its inputs | An optimisation for later, opt-in |
| Recompute all, send all | everything, every action | no comparison, but every store re-reads and recomposes everything | Worse than today |
| Signals (c2) | exact, through method calls | fields become `Signal<T>`; a redesign | Not justified |

Measured (`probe-cost.log`, release, this box):

- **The setup.** The probe crate holds two copies of nijii's Places row. One has 4 precomputed
  test IDs and `has_address`. The other replaces them with 4 `format!` IDs and
  `!place.address.is_empty()`.
- **The action.** One that touches neither (a button tap).

| Rows | Precomputed fields | Row expressions |
|---|---|---|
| 10 | 5.4 µs/action | 10.3 µs (1.9×) |
| 100 | 52 µs | 97 µs (1.9×) |
| 1,000 | 520 µs | 978 µs (1.9×) |

Both scale with the rows on *every* action. Today's snapshot already clones the whole
`Vec<Place>` twice per action; expressions double that. On a phone, expect several times
these numbers. nijii's largest lists are tens of rows, so this is noise for nijii. A screen with
thousands of rows and row expressions should precompute instead, or wait for the snapshot to
become per-field dirty tracking (a change the snapshot wants anyway).

### Row-scoped expressions

An expression that reads the row's item or index becomes
`fn expr_…(&self) -> Vec<T> { self.steps.iter().enumerate().map(|(index, step)| -> T { … }).collect() }`.
The native row reads `store.exprStepHintIsEmpty.getOrElse(index) { false }` in Kotlin, or
`(list.indices.contains(index) ? list[index] : false)` in Swift. A `for` without an index gets
`twinRow`. Model fields can be mixed in (they're bound outside the closure).

The tradeoffs:

- Two lists cross the boundary per row value. The Kotlin store sets them one after the other in
  `changed()`, hence the bounds-safe read.
- TwinReorderable passes the item's index into `items` (not its position on screen), so the
  values stay right during a drag. I checked this in the source; it isn't tested on a device.
- An expression may read one list's rows. Nested `for` over two lists is an error for now.
- The alternative is a generated view record (`StepView` = Step's fields + the computed
  ones). It's atomic and index-free, but it renames the record on the native side and is more
  emitter work. It's worth doing if row expressions become common.

### Semantics mismatches

(a) has one semantics, Rust's, because the expression runs in Rust on both platforms. (b)
would have three. Measured with `semantics.rs` (Rust) and `Semantics.java` (JVM, the same as
Kotlin). Swift's column is from its documented behaviour; there's no Mac here.

| | Rust (a) | Kotlin | Swift |
|---|---|---|---|
| `"José".len()` | 5 (bytes) | 4 (UTF-16) | 4 (graphemes) |
| `"👍🏽"` length | 8 | 4 | 1 |
| `"👨‍👩‍👧"` length | 18 | 8 | 1 |
| `i32::MAX + 1` | panics in debug, wraps in release | wraps | traps (crash) |
| `1.0` as text | `1` | `1.0` | `1.0` |
| `1e21` as text | `1000000000000000000000` | `1.0E21` | `1e+21` |
| `1.5e-7` as text | `0.00000015` | `1.5E-7` | `1.5e-07` |

Three mismatches remain with (a):

- **Bound fields vs expressions.** `Text(progress)` on an f64 field is formatted natively
  (`1.0`), while `Text(progress + 0.0)` is formatted by Rust (`1`). Fix: format bound numbers in
  Rust too, or say so.
- **`len()` is bytes.** `name.len() > 20` is a byte limit. That's correct Rust, but it isn't
  what a designer means.
- **Overflow differs between `cargo test` (debug: panic) and the app.** `twinui build android`
  builds release, so it wraps.

### The editor and the generated reference

An expression is real Rust inside the expansion, so rust-analyzer analyses it like any code
(`ra.json`, probing emergency.rs):

| In a view expression | Result |
|---|---|
| hover `modal` in `shown: modal == FOUND` | `let modal: &String`, the field `modal: String`; go to definition: the struct field (line 45) |
| hover `FOUND` | `const FOUND: &str = "found"` and its doc; go to definition line 21 |
| hover / go to `self.direction()` | `fn direction(&self) -> Option<String>`, line 345 |
| hover `.is_some()`, `.count()` | std's docs with the types filled in (`T = String`) |
| hover `step` in a row expression | `step: &Step`; go to definition: the `for step` binding |
| hover `step.id`, closure `s.checked` | the record field |
| references of the field `modal` | 19, including all 5 view expressions |
| rename `modal` → `dialog` from the view | edits the struct, 14 impl uses and the 5 view expressions |
| completion `self.direction().is_s\|` | Option's methods |
| completion `format!("{}", sec\|` (an unknown name, so the screen doesn't check) | the screen's fields (`seconds_left`, …), then module items |
| diagnostics with typos | the checker's error at 482:43; rust-analyzer's own `expected bool, found usize` at 516 |

How completion was made to work (72ee69e): each expression is also emitted in the editor-only
part of the expansion, with every field bound as a local. That part comes first, whether the
screen checks or not, because rust-analyzer's completion re-expands with a placeholder and needs
the same shape up to the cursor.

Hover lists some entries twice (the binding and the field), because a view token now maps to
several places.

The generated reference (`docs/reference/elements.md`, `twinui::view`) gains one "Expressions"
section, and Text's and `id:`'s "takes" mention expressions. That's all; with (b) it would have
been a grammar.

### What can go wrong at runtime that couldn't before

Mechanically, nothing new: a hand-written getter can panic today, in the same places. What's
new is that the view is where people write quick slicing, indexing and `unwrap()`, and those
have no name a test would call. `probe-panic.log`, with `Text(&name[..name.len().min(1)])`
(fine for `""` and `"Ada"`):

1. The first read of the Default state shows `""`. After `update(name = "Ada")` it shows `"A"`.
2. The action that sets `"Émile"` panics at `src/lib.rs:72:27`, which is the view's line and
   column: `byte index 1 is not a char boundary; it is inside 'É'`. The panic happens in the
   *after* snapshot, so the state has changed but no store was told; the screen still shows
   `"A"`.
3. A store re-reading it panics too.
4. Every later action panics in its *before* snapshot. The screen is wedged until the state
   changes some other way.
5. An expression that panics on the Default state (`&name[..1]`) panics on the screen's
   first read.

On the device, UniFFI catches the panic:

- Kotlin throws `InternalException(message)` from the click handler or the store's init.
  Nothing catches it, so the app crashes.
- Swift's `try! rustCall` crashes too.
- twinui installs no panic hook, so the file:line goes to stderr and never reaches logcat.

Mitigations:

- (1) A panic hook that logs location to logcat/os_log. Cheap; worth having regardless.
- (2) Wrap each expression in `catch_unwind` in the snapshot and the getter, returning
  `false`/`""` and logging once. That turns a crash into a wrong value.
- (3) Lint the obvious panickers in the checker (`[..]` slicing, `unwrap`, `expect`, `/` on
  integers) with a "move it to a getter and test it" hint.

## 3. The prototype

| Piece | Where |
|---|---|
| Parse: anything that isn't the view's own form becomes `Value::Expr(syn::Expr)`. `role == "x"` stays the view's comparison; `modal == FOUND` is an expression. An `if`'s outer `!` stays the view's, so `x` and `!x` share one method. | ast.rs `value_or_expr`, `if_expression` |
| Resolve names, generate the method (`expr_<words>`, deduplicated), the row `Vec` form, and the editor twin | check.rs `expression`, `editor_expr`; expr.rs (free names, `as_text`, `slug`) |
| `ViewText` / `view_text` with the diagnostic wording | crates/twinui/src/lib.rs `__private` |
| Rust: `impl State { expr_… }` beside the user's impl; the getters join the snapshot | rust.rs |
| Kotlin / Swift: `store.exprX`, row reads at the index, `List<Boolean>` / `[Bool]` | kotlin.rs, swift.rs |
| Component parameters inside an expression are substituted as tokens | ast.rs `substitute_tokens` |
| Tests: getters shared by `x`/`!x`, the emitted Kotlin/Swift/Rust, the checker's three errors, the old forms unchanged | tests/expressions.rs |

Size: +793 / −55 in crates (expr.rs 214, check.rs +269, ast.rs +114, tests 115).

Before nijii changed, its generated Kotlin and Swift were byte-identical to `spike-dsl`'s. After
it changed, 9 screens differ: they read `expr_*` getters instead of the removed ones.

**nijii (e922d6b).** Every view getter that was only a one-line negation, `is_empty`,
`is_some`, comparison, single method call or `format!` became an expression. So did the 10
row fields computable from their own record and index. Test IDs are the same strings.

- −130 / +49 lines in nijii's src (−81).
- The row builders `item()` and `place()` no longer take an index.
- The stores read 202 values instead of 196: 25 model expressions and 10 row lists replace the
  32 getters and 10 record fields.

```rust
// before                                         // after
fn modal_catch_up(&self) -> bool {                Modal(shown: modal == CATCH_UP_WARNING || modal == CATCH_UP_EXPIRED, …)
    self.modal == CATCH_UP_WARNING
        || self.modal == CATCH_UP_EXPIRED }
Modal(shown: modal_catch_up, …)

has_hint: s.hint.is_some(),   // in the row builder
if step.has_hint {                                if !step.hint.is_empty() {
edit_id: format!("contacts-item-{index}-edit"),
CircleAction(…, tag: contact.edit_id)             CircleAction(…, tag: format!("contacts-item-{index}-edit"))
```

**Proof.**

- `cargo test --workspace`: 79 pass, 0 fail.
- `twinui generate android --app examples/nijii` and `generate ios`: both write their projects.
- `twinui build android --app examples/nijii --abis x86_64`: app-debug.apk builds, so the
  generated Compose compiles against the UniFFI bindings.
- Not done: a device run (none was asked for), and an iOS compile (no Mac). The generated
  Swift uses only constructs the existing emitter already uses (`indices.contains`, ternaries).

## Cost to finish

| Item | Estimate |
|---|---|
| Panic hook (location to logcat/os_log) and a decision on `catch_unwind` per expression | 0.5 day |
| Compile-fail tests (trybuild) pinning the rustc messages above | 0.5 day |
| Numbers and colors as expressions (`progress:`, `size:`, conditional `background:`): a wanted type per attribute | 2 days |
| `t("key", count: expr)`: arguments as expressions (the translation getters) | 1–2 days |
| Row values as a generated view record instead of parallel lists (if rows grow) | 1–2 days |
| Bound numbers formatted by Rust too (one formatting rule) | 0.5 day |
| Polish: names (`exprFormatStepsIterFilterSSChecked` is debuggable, but long), lints for panickers, docs | 1 day |
| iOS compile of the generated Swift | on the Mac |

The current scope (bool and text, rows) is done. Roughly a week more covers numbers, colors,
`t()` arguments and the hardening.

## Open questions for the owner

1. **Logic in views.** With expressions, a view can hold any Rust, including `tr(…)` calls and
   nijii-core functions. Allow anything (rustc is the limit), or lint toward "one line, no
   calls outside the screen"?
2. **A panicking expression:** crash (today's getter behaviour, loud), or return
   `false`/`""` and log (quiet, wrong UI)? Or crash in debug builds and degrade in release?
3. **Formatting:** should bound numeric fields also be formatted by Rust, so `Text(x)` and
   `Text(x + 1)` agree (a visible change: `1.0` becomes `1`)?
4. **Rows:** keep parallel lists, or generate a view record per row type?
5. **Change tracking:** accept "every expression twice per action", or move the snapshot to
   per-field dirty tracking (useful for big lists with or without expressions)?
6. **Naming:** `expr_<words>` in Android Studio and Xcode, or numbered (`expr_3`) for stability
   across edits?

## Files

- `docs/spikes/view-expressions/`:
  - `getters.tsv`: the classification, built by `getters.py` and `classify.py`.
  - `bad-expressions.log`: the compiler output for the deliberate mistakes.
  - `probe_*.rs`, `probe_Cargo.toml`, `probe-cost.log`, `probe-panic.log`: the cost and panic
    probe (a standalone crate depending on this tree's twinui; run with its own target dir).
  - `semantics.rs`, `Semantics.java`: the string and number semantics comparison.
  - `lsp_probe.py`, `probes.json`, `typo_probes.json`, `ra.json`: the rust-analyzer probe.
