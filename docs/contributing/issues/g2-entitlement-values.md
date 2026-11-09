# CLI groundwork G2: entitlements with values

**Labels:** `cli`, `size: S`  
**Size:** S  
**Spec:** [docs/contributing/capabilities.md](../capabilities.md#what-the-cli-cant-express-yet), "What the CLI can't express yet", G2

## Summary

`ios-entitlements` writes each key as `<true/>`. Push needs `aps-environment` = `development` or `production`, Sign in with Apple `com.apple.developer.applesignin` = `["Default"]`, and associated domains a list. Recommended shape: `ios-entitlements` also takes a table, `{ "aps-environment" = "development" }`, with a twinui.toml setting allowed as a value. A release archive may need another value than a debug build: agree that with the signing code (`ios_ship.rs`, `twinui build ios --archive`).

Needed by: remote push, sign-in (Apple), any associated domains. It lands as its own PR, before the capability that needs it.

## Acceptance

- [ ] `ios-entitlements` takes keys (as today, `<true/>`) and a table of key → string, bool or list of strings.
- [ ] A value may name a setting in the capability's twinui.toml section; a missing one is a generate-time error naming the key.
- [ ] A value that differs between Debug and an archive (`aps-environment`) has a documented way to say so, and `twinui build ios --archive` uses the right one.
- [ ] `twinui doctor` checks that the profile grants each entitlement with its value (today it checks keys).
- [ ] The existing capabilities' entitlements come out unchanged (twinui-notifications' time-sensitive).
- [ ] Tests beside the existing ones in `crates/twinui-cli` (or `crates/twinui-dsl`), `scripts/verify rust swift android` passing (and `scripts/verify ios` on a Mac for anything iOS), and a CHANGELOG entry under **Added** (or **Maintainers** if no app sees it). Apps that don't use it generate exactly what they did (the goldens and the examples' generated projects unchanged).
