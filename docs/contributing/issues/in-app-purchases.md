# Capability: in-app purchases (twinui-store)

**Labels:** `capability`, `size: L`, `blocked`  
**Size:** L  
**Spec:** [docs/contributing/capabilities/in-app-purchases.md](../capabilities/in-app-purchases.md)

## Summary

Sell digital goods through each platform's store (consumables, non-consumables, subscriptions) with the store's own sheet and localised prices, restore what the user owns, and never lose a purchase that completes while the app isn't running. Suggested last: it needs the most account setup and is the hardest to test without it.

The spec has the proposed Rust API, the platform APIs, permissions and store review, threading and lifecycle, what differs between the platforms, and a test plan. A different design starts as a change to the spec (docs/contributing/README.md, "Proposing a design change").

## Blocked by

G8 ([g8-storekit-configuration.md](g8-storekit-configuration.md)) for StoreKit testing; a server of the app's own for verification; store accounts (an App Store Connect app and a Play Console internal testing track) beyond the fake and Xcode's StoreKit testing.

## Acceptance

From the spec:

- [ ] Products, purchase (consumable, non-consumable, subscription), finish and restore work in
      Xcode's StoreKit Testing on the simulator, with a Maestro flow.
- [ ] The same on Android against an internal testing track (manual; listed in the PR).
- [ ] An unfinished purchase comes back through `on_purchase` after a relaunch, on both.
- [ ] Pending purchases: iOS's Ask to Buy in StoreKit Testing → `Pending`, then an update when
      approved.
- [ ] `Denied`, `Cancelled`, `AlreadyOwned` reached and shown.
- [ ] The reference page covers server verification, store policies (linked), and the test setup
      for both stores.
- [ ] Unit tests, example, flow, CHANGELOG per the definition of done.

And:

- [ ] Everything in the definition of done ([capabilities.md](../capabilities.md#definition-of-done)): the crate's layout, doc comments, unit tests with a fake, both adapters, an example in `examples/capabilities` with model tests, a Maestro flow on both platforms, `scripts/verify rust swift android semver` (and `ios` on a Mac), `docs/reference/twinui-<name>.md`, the README, how-it-works.md and using-twinui.md tables, and a CHANGELOG entry.
