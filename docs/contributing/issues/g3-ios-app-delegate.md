# CLI groundwork G3: an iOS application delegate capabilities can hook

**Labels:** `cli`, `size: S`  
**Size:** S  
**Spec:** [docs/contributing/capabilities.md](../capabilities.md#what-the-cli-cant-express-yet), "What the CLI can't express yet", G3

## Summary

The generated `TwinApp` has no `UIApplicationDelegate`, so nothing receives `application(_:didRegisterForRemoteNotificationsWithDeviceToken:)` or `didReceiveRemoteNotification:fetchCompletionHandler:`. Recommended shape: a generated `TwinAppDelegate` (`@UIApplicationDelegateAdaptor`) that forwards the delegate calls to the capabilities that register (`ios-delegate = "TwinPush.delegate"` in their metadata).

Needed by: remote push. It lands as its own PR, before the capability that needs it.

## Acceptance

- [ ] A capability's `ios-delegate` puts a `TwinAppDelegate` into the generated App.swift, forwarding device-token registration (and its failure) and remote notifications with their completion handler to each registered delegate.
- [ ] An app with no capability that registers one gets the App.swift it gets today.
- [ ] twinui-notifications' notification-center delegate keeps working with it in place: examples/notes' flows pass unchanged on the iOS simulator.
- [ ] `scripts/swift-check-linux` parses it, and `scripts/verify ios` builds an example that has it.
- [ ] Tests beside the existing ones in `crates/twinui-cli` (or `crates/twinui-dsl`), `scripts/verify rust swift android` passing (and `scripts/verify ios` on a Mac for anything iOS), and a CHANGELOG entry under **Added** (or **Maintainers** if no app sees it). Apps that don't use it generate exactly what they did (the goldens and the examples' generated projects unchanged).
