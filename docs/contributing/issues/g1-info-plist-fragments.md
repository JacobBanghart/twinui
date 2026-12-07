# CLI groundwork G1: Info.plist fragments from a capability

**Labels:** `cli`, `size: S`  
**Size:** S  
**Spec:** [docs/contributing/capabilities.md](../capabilities.md#what-the-cli-cant-express-yet), "What the CLI can't express yet", G1

## Summary

A capability can only add usage strings to an app's Info.plist today: `ios-info` writes `INFOPLIST_KEY_<key>` build settings, which Xcode honours for the keys it knows. Arrays and dictionaries (`UIBackgroundModes`, `BGTaskSchedulerPermittedIdentifiers`, `NSLocationTemporaryUsageDescriptionDictionary`, `CFBundleURLTypes` entries, `LSApplicationQueriesSchemes`) can't be expressed. Recommended shape: a capability's `ios/Info.plist` fragment, merged into the partial Info.plist the CLI already writes (`ios.rs`), the way Gradle merges `android/AndroidManifest.xml`; values written `$(twinui:<key>)` come from the capability's twinui.toml section.

Needed by: background work, remote push, location (background), sign-in (only with Google's iOS SDK). It lands as its own PR, before the capability that needs it.

## Acceptance

- [ ] A capability's `ios/Info.plist` fragment is merged into the generated app's Info.plist: strings, arrays and dictionaries.
- [ ] Two capabilities adding to the same array both get their entries, once each; two giving one key different scalar values is an error naming both.
- [ ] `$(twinui:<key>)` takes the value from the capability's twinui.toml section; a missing key is a generate-time error naming it, as `ios-info` does.
- [ ] The app's own keys (`CFBundleURLTypes` for `links`, `NSPinnedDomains`) still come out the same.
- [ ] docs/contributing/capabilities.md (the file layout and the table of what the CLI does with each file) says how to use it.
- [ ] Tests beside the existing ones in `crates/twinui-cli` (or `crates/twinui-dsl`), `scripts/verify rust swift android` passing (and `scripts/verify ios` on a Mac for anything iOS), and a CHANGELOG entry under **Added** (or **Maintainers** if no app sees it). Apps that don't use it generate exactly what they did (the goldens and the examples' generated projects unchanged).
