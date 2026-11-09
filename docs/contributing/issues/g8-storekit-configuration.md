# CLI groundwork G8: a StoreKit configuration in the iOS scheme

**Labels:** `cli`, `size: S`  
**Size:** S  
**Spec:** [docs/contributing/capabilities.md](../capabilities.md#what-the-cli-cant-express-yet), "What the CLI can't express yet", G8

## Summary

Xcode's StoreKit Testing needs a `.storekit` file set on the scheme's run action, and the generated XcodeGen project has no way to say so. Recommended shape: twinui.toml `[store] storekit-config = "…"`, written into the scheme's run options (XcodeGen's scheme `storeKitConfiguration`, as far as we know: check its docs).

Needed by: in-app purchases (testing without App Store Connect). It lands as its own PR, before the capability that needs it.

## Acceptance

- [ ] `[store] storekit-config = "Products.storekit"` (relative to the app) goes into the generated scheme's run action; a missing file is a generate-time error naming the key.
- [ ] Archives (`twinui build ios --archive`) are unaffected.
- [ ] On a Mac, an example's StoreKit products load on the simulator from that file (a short flow or a test).
- [ ] Tests beside the existing ones in `crates/twinui-cli` (or `crates/twinui-dsl`), `scripts/verify rust swift android` passing (and `scripts/verify ios` on a Mac for anything iOS), and a CHANGELOG entry under **Added** (or **Maintainers** if no app sees it). Apps that don't use it generate exactly what they did (the goldens and the examples' generated projects unchanged).
