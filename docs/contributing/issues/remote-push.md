# Capability: remote push (twinui-push)

**Labels:** `capability`, `size: L`, `needs decision`, `blocked`  
**Size:** L  
**Spec:** [docs/contributing/capabilities/remote-push.md](../capabilities/remote-push.md)

## Summary

The app's server sends a message to one phone: a notification the OS shows (tapping it opens the app where the message says) or data the app's Rust receives. The most asked-for of the large capabilities, and the one that needs the most groundwork.

The spec has the proposed Rust API, the platform APIs, permissions and store review, threading and lifecycle, what differs between the platforms, and a test plan. A different design starts as a change to the spec (docs/contributing/README.md, "Proposing a design change").

## Blocked by

G1, G2 and G3 ([g1-info-plist-fragments.md](g1-info-plist-fragments.md), [g2-entitlement-values.md](g2-entitlement-values.md), [g3-ios-app-delegate.md](g3-ios-app-delegate.md)); a hook in twinui-notifications; a provisioning profile with Push Notifications for devices.

## Before starting

- The owner's decision: APNs on iOS and FCM on Android (recommended: no SDK on iOS), or FCM on both. Record it in docs/decisions.md.

## Acceptance

From the spec:

- [ ] The owner's decision (A or B) recorded in docs/decisions.md.
- [ ] G1, G2, G3 built, with CLI tests, and apps without push unchanged (goldens).
- [ ] `register` returns a token on an Android emulator with Play services and a Firebase test
      project, and on an iOS simulator.
- [ ] A notification sent in front, in the background and to a killed app shows, and its tap
      reaches `on_opened` with the data, on both (iOS via `simctl push`).
- [ ] A data message reaches `on_message` with the app in the background on Android; a
      `content-available` one on iOS (device, when available).
- [ ] twinui-notifications' alerts and their taps work exactly as before (examples/notes flows
      pass unchanged).
- [ ] Unit tests, example, flows, reference page (setup for Firebase and APNs, both payloads),
      CHANGELOG per the definition of done.

And:

- [ ] Everything in the definition of done ([capabilities.md](../capabilities.md#definition-of-done)): the crate's layout, doc comments, unit tests with a fake, both adapters, an example in `examples/capabilities` with model tests, a Maestro flow on both platforms, `scripts/verify rust swift android semver` (and `ios` on a Mac), `docs/reference/twinui-<name>.md`, the README, how-it-works.md and using-twinui.md tables, and a CHANGELOG entry.
