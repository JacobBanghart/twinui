# Capability: in-app browser and web view (twinui-web)

**Labels:** `capability`, `size: M`  
**Size:** S (part 1) + M (part 2)  
**Spec:** [docs/contributing/capabilities/web-view.md](../capabilities/web-view.md)

## Summary

Part 1: show a web page without leaving the app, in the system's in-app browser (SFSafariViewController, a Custom Tab). Part 2: web content inside a screen, with an origin-checked bridge to the app's Rust. Part 1 is small and most apps need only it: it can be its own PR, and a good second capability.

The spec has the proposed Rust API, the platform APIs, permissions and store review, threading and lifecycle, what differs between the platforms, and a test plan. A different design starts as a change to the spec (docs/contributing/README.md, "Proposing a design change").

## Blocked by

Part 1: nothing. Part 2: G4 ([g4-capability-views.md](g4-capability-views.md)).

## Acceptance

From the spec:

- [ ] Part 1: `browse` opens SFSafariViewController / a Custom Tab; iOS reports `Closed`.
- [ ] Part 2 (after G4): a `Native("TwinWebView", web: …)` shows the content; events reach the app.
- [ ] The bridge works both ways for a listed origin and is absent for any other origin and for
      subframes (test with an iframe from another origin in the example's HTML).
- [ ] Links outside `allowed_hosts` go to the browser.
- [ ] No reload on rotation (Android).
- [ ] No `addJavascriptInterface`, no file access, no mixed content.
- [ ] Unit tests, example, flows, reference page, CHANGELOG per the definition of done.

And:

- [ ] Everything in the definition of done ([capabilities.md](../capabilities.md#definition-of-done)): the crate's layout, doc comments, unit tests with a fake, both adapters, an example in `examples/capabilities` with model tests, a Maestro flow on both platforms, `scripts/verify rust swift android semver` (and `ios` on a Mac), `docs/reference/twinui-<name>.md`, the README, how-it-works.md and using-twinui.md tables, and a CHANGELOG entry.
