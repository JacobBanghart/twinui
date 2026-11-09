# Capability: location, in the foreground (twinui-location, phase 1)

**Labels:** `capability`, `size: M`  
**Size:** M  
**Spec:** [docs/contributing/capabilities/location.md](../capabilities/location.md)

## Summary

Where the phone is now (one fix) and a stream of fixes while a screen shows it, with the "while using the app" permission asked when a feature first needs it, and "approximate" handled. Background location (phase 2) is out of scope: it needs G1, a separate permission and a store declaration, and should wait for an app that needs it.

The spec has the proposed Rust API, the platform APIs, permissions and store review, threading and lifecycle, what differs between the platforms, and a test plan. A different design starts as a change to the spec (docs/contributing/README.md, "Proposing a design change").

## Blocked by

Nothing for phase 1.

## Before starting

- Open questions in the spec: a `LocationManager` fallback for phones without Play services (phase 1 answers `Unavailable`), and where `open_settings` lives (the spec recommends `twinui::platform`, once a second capability needs it).

## Acceptance

From the spec:

- [ ] `request_permission` shows the system prompt only when called, and answers with the user's
      choice, including approximate on Android 12+ and iOS.
- [ ] `current` returns the emulator's or simulator's set location within the timeout; `Timeout`
      when none comes.
- [ ] `watch` delivers updates in the foreground, pauses in the background, resumes, and stops when
      the handle is dropped (no more callbacks, the platform's updates removed).
- [ ] `ServicesOff` when location is off; `Denied` without a prompt after a refusal.
- [ ] The Info.plist reason comes from twinui.toml; a missing one is a build error naming the key.
- [ ] Unit tests, example, flow, reference page, CHANGELOG per the definition of done.

And:

- [ ] Everything in the definition of done ([capabilities.md](../capabilities.md#definition-of-done)): the crate's layout, doc comments, unit tests with a fake, both adapters, an example in `examples/capabilities` with model tests, a Maestro flow on both platforms, `scripts/verify rust swift android semver` (and `ios` on a Mac), `docs/reference/twinui-<name>.md`, the README, how-it-works.md and using-twinui.md tables, and a CHANGELOG entry.
