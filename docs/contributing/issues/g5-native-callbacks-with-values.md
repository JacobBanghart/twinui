# View language G5: Native arguments that send values back

**Labels:** `cli`, `size: M`, `needs decision`  
**Size:** S–M  
**Spec:** [docs/contributing/capabilities.md](../capabilities.md#what-the-cli-cant-express-yet), "What the CLI can't express yet", G5

## Summary

A `Native` takes values, `bind(field)`, string and number literals, and actions without arguments (a row's index bound in), but not a callback that gives a value back (a map's camera moved, a web view's event). Decision C3 says the escape hatch grows "when an app needs them". The controller pattern (capabilities.md, "Capabilities that are views") avoids needing this for maps and the web view, so this waits for an app or a capability that can't use it.

Needed by: maps and web view only if they don't use the controller pattern. It lands as its own PR, before the capability that needs it.

## Acceptance

- [ ] The syntax and the types allowed are agreed in docs/decisions.md (C3) before building: e.g. `Native("Zoom", on_change: set_zoom)` with `fn set_zoom(&mut self, zoom: f64)`.
- [ ] The checker accepts it and checks the action's argument type; Kotlin passes a `(Double) -> Unit`, Swift a closure, and the CLI's stub for a missing view shows that signature.
- [ ] examples/gallery's Natives use it (tests/coverage.rs), with the goldens and emit tests updated.
- [ ] docs/reference/elements.md (`Native`) and docs/versioning.md's escape-hatch row say what's promised.
- [ ] Tests beside the existing ones in `crates/twinui-cli` (or `crates/twinui-dsl`), `scripts/verify rust swift android` passing (and `scripts/verify ios` on a Mac for anything iOS), and a CHANGELOG entry under **Added** (or **Maintainers** if no app sees it). Apps that don't use it generate exactly what they did (the goldens and the examples' generated projects unchanged).
