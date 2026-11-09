# Capability: background work (twinui-background)

**Labels:** `capability`, `size: M`, `blocked`  
**Size:** M (after G1)  
**Spec:** [docs/contributing/capabilities/background-work.md](../capabilities/background-work.md)

## Summary

Run a piece of Rust while the app isn't open (a sync, an upload, a cache clean-up), at a time the system chooses and under conditions the app asks for (network, charging): WorkManager on Android, BGTaskScheduler on iOS. The API promises no more than the stricter platform.

The spec has the proposed Rust API, the platform APIs, permissions and store review, threading and lifecycle, what differs between the platforms, and a test plan. A different design starts as a change to the spec (docs/contributing/README.md, "Proposing a design change").

## Blocked by

G1 ([g1-info-plist-fragments.md](g1-info-plist-fragments.md)): the Info.plist's task identifiers and background modes.

## Acceptance

From the spec:

- [ ] A one-off job runs on Android after the app's process was killed, with Rust's handler, and
      the example shows it at the next launch.
- [ ] A periodic job runs again (forced twice).
- [ ] Constraints hold: with the emulator's network off (`adb shell svc wifi disable`, `svc data
      disable`), a `needs_network` job doesn't run when forced, and runs once the network is back.
- [ ] An undeclared name → `NotDeclared` on both.
- [ ] iOS: registration in `install`; Info.plist has the identifiers and modes (G1); a simulated
      launch runs the handler and `setTaskCompleted` is called (on a device, when available).
- [ ] The reference page carries the guarantees table.
- [ ] Unit tests, example, flow or script, CHANGELOG per the definition of done.

And:

- [ ] Everything in the definition of done ([capabilities.md](../capabilities.md#definition-of-done)): the crate's layout, doc comments, unit tests with a fake, both adapters, an example in `examples/capabilities` with model tests, a Maestro flow on both platforms, `scripts/verify rust swift android semver` (and `ios` on a Mac), `docs/reference/twinui-<name>.md`, the README, how-it-works.md and using-twinui.md tables, and a CHANGELOG entry.
