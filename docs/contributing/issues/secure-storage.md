# Capability: secure storage (twinui-secure)

**Labels:** `capability`, `size: M`  
**Size:** M  
**Spec:** [docs/contributing/capabilities/secure-storage.md](../capabilities/secure-storage.md)

## Summary

Keep small secrets (tokens, keys, a PIN's hash) encrypted at rest with a key the OS holds, readable only by this app on this phone and gone on uninstall: the Keystore on Android, the Keychain on iOS. Sign-in needs it for refresh tokens.

The spec has the proposed Rust API, the platform APIs, permissions and store review, threading and lifecycle, what differs between the platforms, and a test plan. A different design starts as a change to the spec (docs/contributing/README.md, "Proposing a design change").

## Blocked by

Nothing.

## Before starting

- The spec's open questions (a key that requires the user present, for biometrics later) don't block the first version: note what you chose in the PR.

## Acceptance

From the spec:

- [ ] `set`/`get`/`remove`/`clear` round-trip on both platforms; values survive a process kill and
      an app update.
- [ ] Values are gone after uninstall and reinstall on both (iOS through the first-launch wipe).
- [ ] Android files live under `noBackupFilesDir` and are unreadable without the Keystore key
      (open one: it isn't the value).
- [ ] A value whose key is gone answers `Lost` once, then `None`.
- [ ] `WhenUnlocked` answers `Locked` while the phone is locked (API 28+, and iOS on a device with
      a passcode).
- [ ] A `get` takes under 5 ms on the emulator after warm-up (measured on the example screen), or
      the API changed to callbacks.
- [ ] No permission, entitlement or Info.plist key added.
- [ ] Unit tests, example, flow, reference page, CHANGELOG per the definition of done.

And:

- [ ] Everything in the definition of done ([capabilities.md](../capabilities.md#definition-of-done)): the crate's layout, doc comments, unit tests with a fake, both adapters, an example in `examples/capabilities` with model tests, a Maestro flow on both platforms, `scripts/verify rust swift android semver` (and `ios` on a Mac), `docs/reference/twinui-<name>.md`, the README, how-it-works.md and using-twinui.md tables, and a CHANGELOG entry.
