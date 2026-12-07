# CLI groundwork G4: views a capability ships

**Labels:** `cli`, `size: S`  
**Size:** S  
**Spec:** [docs/contributing/capabilities.md](../capabilities.md#what-the-cli-cant-express-yet), "What the CLI can't express yet", G4

## Summary

`Native("Name", …)` finds views only in the app's own `android/kotlin/` and `ios/` (`project.rs`, `check_natives`), and the generated Compose calls the name unqualified in the app's package. A capability's `@Composable` in `dev.twinui.<name>` isn't found or imported. Recommended shape: `android-views = ["TwinMap"]` and `ios-views = ["TwinMap"]` in the capability's metadata; the CLI checks a screen's `Native("TwinMap", …)` against those too, and imports the capability's package into the generated Kotlin. The capability's module needs `android-compose = true`, which exists.

Needed by: maps, web view (part 2). It lands as its own PR, before the capability that needs it.

## Acceptance

- [ ] `android-views` and `ios-views` in `[package.metadata.twinui]`; a screen's `Native("TwinMap", …)` is found in the capability on both platforms.
- [ ] The generated Kotlin imports the capability's package for that view; nothing is needed in Swift (one module).
- [ ] A view name declared by a capability and by the app, or by two capabilities, is an error naming both.
- [ ] Declaring `android-views` without `android-compose = true` is an error that says to add it.
- [ ] A test capability in the CLI's tests (or the first real one) proves it end to end on both platforms.
- [ ] Tests beside the existing ones in `crates/twinui-cli` (or `crates/twinui-dsl`), `scripts/verify rust swift android` passing (and `scripts/verify ios` on a Mac for anything iOS), and a CHANGELOG entry under **Added** (or **Maintainers** if no app sees it). Apps that don't use it generate exactly what they did (the goldens and the examples' generated projects unchanged).
