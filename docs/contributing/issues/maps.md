# Capability: maps (twinui-maps)

**Labels:** `capability`, `size: L`, `needs decision`, `blocked`  
**Size:** L (after G4)  
**Spec:** [docs/contributing/capabilities/maps.md](../capabilities/maps.md)

## Summary

An interactive map in a screen with the app's places as pins: the platform's gestures, pin selection, the camera moved from Rust, and optionally the user's own dot. It's a view, so it uses the controller pattern (capabilities.md, "Capabilities that are views").

The spec has the proposed Rust API, the platform APIs, permissions and store review, threading and lifecycle, what differs between the platforms, and a test plan. A different design starts as a change to the spec (docs/contributing/README.md, "Proposing a design change").

## Blocked by

G4 ([g4-capability-views.md](g4-capability-views.md)); twinui-location ([location.md](location.md)) for the user's dot.

## Before starting

- The owner's decision on the SDK: MapKit and Google Maps (recommended: the platform's own), or MapLibre on both. Record it in docs/decisions.md.

## Acceptance

From the spec:

- [ ] The owner's choice of SDK recorded in docs/decisions.md.
- [ ] G4 built, with CLI tests: the CLI finds `TwinMap` in the capability, imports it in the
      generated Kotlin, and apps without it are unchanged.
- [ ] Markers, camera moves, fit, selection both ways, and the camera callback work on both.
- [ ] The same `MapCamera` shows about the same area on both: the example's place 3 at
      `across_m: 2000` (compare screenshots; within a zoom step).
- [ ] The user's dot shows only with location permission; no prompt from this crate.
- [ ] A missing `android-api-key` is a build error naming the key.
- [ ] Unit tests, example, flow, reference page (key setup, attribution), CHANGELOG per the
      definition of done.

And:

- [ ] Everything in the definition of done ([capabilities.md](../capabilities.md#definition-of-done)): the crate's layout, doc comments, unit tests with a fake, both adapters, an example in `examples/capabilities` with model tests, a Maestro flow on both platforms, `scripts/verify rust swift android semver` (and `ios` on a Mac), `docs/reference/twinui-<name>.md`, the README, how-it-works.md and using-twinui.md tables, and a CHANGELOG entry.
