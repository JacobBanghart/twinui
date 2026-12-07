# Capability: biometrics (twinui-biometrics)

**Labels:** `capability`, `size: M`, `needs decision`  
**Size:** S–M (M with G7)  
**Spec:** [docs/contributing/capabilities/biometrics.md](../capabilities/biometrics.md)

## Summary

Ask "is this the phone's owner?" with Face ID, Touch ID or the fingerprint/face unlock, optionally falling back to the PIN or passcode, and learn whether the user passed, cancelled or can't use biometrics.

The spec has the proposed Rust API, the platform APIs, permissions and store review, threading and lifecycle, what differs between the platforms, and a test plan. A different design starts as a change to the spec (docs/contributing/README.md, "Proposing a design change").

## Blocked by

The owner's decision on Android's prompt: androidx.biometric (which needs a FragmentActivity: G7, [g7-fragment-activity.md](g7-fragment-activity.md)) or the framework's BiometricPrompt. The spec recommends androidx.biometric, and asks to check first whether androidx.biometric 1.4 can prompt from a plain ComponentActivity, which would make G7 unnecessary.

## Before starting

- Record the decision as a row in docs/decisions.md (status **open** until the owner answers).

## Acceptance

From the spec:

- [ ] `availability` reports `Ready`, `NotEnrolled` and `Unavailable` correctly on an emulator and
      a simulator set up for each.
- [ ] A match → `Ok(())`; Cancel/Back → `Cancelled`; lockout → `LockedOut`, on both.
- [ ] `allow_device_credential` lets the PIN or passcode pass on both.
- [ ] iOS: the Face ID usage prompt shows the app's `face-id-reason`; refusing it → `Denied`.
- [ ] Android: the prompt survives a rotation and still answers.
- [ ] Generated projects of apps that don't use it are unchanged (goldens), whatever G7 does.
- [ ] Unit tests, example, flow, reference page, CHANGELOG per the definition of done.

And:

- [ ] Everything in the definition of done ([capabilities.md](../capabilities.md#definition-of-done)): the crate's layout, doc comments, unit tests with a fake, both adapters, an example in `examples/capabilities` with model tests, a Maestro flow on both platforms, `scripts/verify rust swift android semver` (and `ios` on a Mac), `docs/reference/twinui-<name>.md`, the README, how-it-works.md and using-twinui.md tables, and a CHANGELOG entry.
