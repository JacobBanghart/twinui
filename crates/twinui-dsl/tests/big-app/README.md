# The test-only app

An app's worth of screens for twinui's own tests, never built: no Cargo.toml, no model code
behind its `impl`s. The examples show twinui and get built; this is the input that's the size and
shape of a real app's screens, so the tests that cut screens up or turn components into functions
have enough to cut:

- `tests/emit.rs`: `split_screens_are_the_whole_screens_cut_up` (Trip's stops are rows of over
  200 lines, with rows of the crew in them) and `component_functions_are_the_components_written_in_place`
  (components with children in a Column, a Row, a Box and a Modal, at a screen's root, with named
  slots and an optional one, in rows and in each other's slots);
- `tests/lower.rs`: what holds for every lowered tree.

It has the shapes nijii (Back to Safety) gave those tests while it lived in examples/, without
its code: nijii is its own repository now (CHANGELOG.md, Maintainers).

`twinui.toml` and `theme.toml` are read as an app's; `src/components.rs` is its shared
components, a module of `src/lib.rs` as in an app.
