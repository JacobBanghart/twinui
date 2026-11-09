# Capability: share sheet (twinui-share)

**Labels:** `capability`, `size: S`, `good first issue`  
**Size:** S  
**Spec:** [docs/contributing/capabilities/share.md](../capabilities/share.md)

## Summary

Show the platform's share sheet with the app's text, a link or files, and tell the app whether something was chosen and where, as far as each platform says. No permission, no SDK and no CLI change, so it's the best first capability: it walks the whole definition of done on a small surface.

The spec has the proposed Rust API, the platform APIs, permissions and store review, threading and lifecycle, what differs between the platforms, and a test plan. A different design starts as a change to the spec (docs/contributing/README.md, "Proposing a design change").

## Blocked by

Nothing.

## Acceptance

From the spec:

- [ ] `share` with text, a URL, one file and three files shows the platform's sheet on both.
- [ ] A file from `data_dir()` opens in the target (Files on iOS, a viewer on Android).
- [ ] A file outside data_dir/cache → `NotShareable`, without a sheet.
- [ ] iOS: dismissed → `Err(Cancelled)`; Copy → `Shared { target: Some("com.apple.UIKit.activity.CopyToPasteboard") }`.
- [ ] Android: a chosen app → `Shared { target: Some(package) }`; dismissed → `HandedOff`.
- [ ] No crash on an iPad simulator.
- [ ] Unit tests, example, flow and docs per the definition of done.

And:

- [ ] Everything in the definition of done ([capabilities.md](../capabilities.md#definition-of-done)): the crate's layout, doc comments, unit tests with a fake, both adapters, an example in `examples/capabilities` with model tests, a Maestro flow on both platforms, `scripts/verify rust swift android semver` (and `ios` on a Mac), `docs/reference/twinui-<name>.md`, the README, how-it-works.md and using-twinui.md tables, and a CHANGELOG entry.
