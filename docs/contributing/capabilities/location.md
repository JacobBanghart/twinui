# Location: `twinui-location`

**Size:** M for the foreground (phase 1); L with background location (phase 2). **Depends on:**
nothing for phase 1; G1 for phase 2. **Used by:** maps (the user's dot), and any "near me" feature.

## Goal

Phase 1: where the phone is now (one fix), and a stream of fixes while a screen shows it. The
user is asked "while using the app" when they first use a feature that needs it, and may answer
"approximate".

Phase 2: updates while the app is in the background (a run tracker, a safety check-in). This has a
separate permission, a store declaration and a visible indicator on both platforms. Only build it
when an app needs it.

## Proposed Rust API (phase 1)

```rust
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq)]
pub enum LocationAccuracy {
    /// Within a few metres where the phone can: GPS. More battery.
    Precise,
    /// Within about a kilometre (Android's coarse, iOS's reduced accuracy). Less battery; all the
    /// user may allow.
    Approximate,
}

#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq)]
pub enum LocationPermission {
    NotAsked,
    /// Refused, or restricted (parental controls, MDM). After this, request_permission doesn't
    /// prompt again: send the user to the app's settings.
    Denied,
    WhileUsing { precise: bool },
    /// Phase 2.
    Always { precise: bool },
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct LocationFix {
    pub latitude: f64,
    pub longitude: f64,
    /// The radius in metres within which the phone is, at 68% confidence on Android
    /// (Location.getAccuracy) and as iOS's horizontalAccuracy. Treat both as "about".
    pub accuracy_m: f64,
    pub altitude_m: Option<f64>,
    pub speed_mps: Option<f64>,
    pub heading_deg: Option<f64>,
    /// When the fix was taken (ms since the Unix epoch), not when it arrived.
    pub at_ms: i64,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct LocationRequest {
    pub accuracy: LocationAccuracy,
    /// A fix at most this old is good enough (0: a fresh one).
    pub max_age_ms: u32,
    pub timeout_ms: u32,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct LocationWatch {
    pub accuracy: LocationAccuracy,
    /// Only after moving this far (iOS distanceFilter, Android setMinUpdateDistanceMeters).
    pub min_distance_m: f64,
    /// A hint for how often: Android's interval. iOS has no time interval and ignores it.
    pub interval_ms: u32,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum LocationError {
    Denied,
    /// Location is off for the whole phone (Settings › Location).
    ServicesOff,
    /// No fix within the timeout.
    Timeout,
    /// No location provider: no Google Play services on this Android, or no platform installed.
    Unavailable,
    Busy,
    Failed { message: String },
}

pub fn permission() -> LocationPermission;
/// Asks "while using the app" for `accuracy` (Precise asks for both, so the user can pick
/// approximate). The answer is the permission after the prompt, or now if nothing was asked.
pub fn request_permission(accuracy: LocationAccuracy, answer: impl FnOnce(LocationPermission) + Send + 'static);
/// Opens this app's page in the system settings (after Denied); false if it couldn't.
pub fn open_settings() -> bool;
/// One fix. Never prompts: answers Denied when not allowed.
pub fn current(request: LocationRequest, answer: impl FnOnce(Result<LocationFix, LocationError>) + Send + 'static);
/// Fixes while the app is in the foreground, on the UI thread, until the handle is dropped or
/// stopped. They pause while the app is in the background and resume when it comes back (phase 1).
pub fn watch(request: LocationWatch, handler: impl Fn(Result<LocationFix, LocationError>) + Send + Sync + 'static) -> LocationUpdates;

pub struct LocationUpdates { /* id */ }
impl LocationUpdates { pub fn stop(self); }
impl Drop for LocationUpdates { /* stops */ }

#[uniffi::export(with_foreign)]
pub trait LocationPlatform: Send + Sync {
    fn permission(&self) -> LocationPermission;
    fn request_permission(&self, precise: bool);
    fn open_settings(&self) -> bool;
    fn current(&self, id: u64, request: LocationRequest);
    fn start_updates(&self, id: u64, request: LocationWatch);
    fn stop_updates(&self, id: u64);
}
#[uniffi::export] pub fn install_location_platform(platform: Arc<dyn LocationPlatform>);
#[uniffi::export] pub fn location_permission_answered(permission: LocationPermission);
#[uniffi::export] pub fn location_fixed(id: u64, fix: LocationFix);
#[uniffi::export] pub fn location_failed(id: u64, error: LocationError);
```

A screen keeps its `LocationUpdates` in a field, starts it in `on_start` and drops it in
`on_stop`, so updates follow what's seen, as the lifecycle table in docs/how-it-works.md
intends. Rust ends the stream at a `Denied` or `ServicesOff` and tells the handler.

`open_settings` is general (any permission's page), and twinui-location doesn't own it. Either it
moves to the runtime (`twinui::platform::open_app_settings()`) when a second capability needs it,
or the first capability to build it puts it in the runtime from the start. Decide in the PR.

## Platform implementations

**Android: Fused Location Provider** (`com.google.android.gms:play-services-location`, pinned;
21.x at the time of writing, so check the current version)
- `LocationServices.getFusedLocationProviderClient(app)`.
- `current`: `getCurrentLocation(CurrentLocationRequest.Builder().setPriority(…)
  .setMaxUpdateAgeMillis(max_age_ms).setDurationMillis(timeout_ms).build(), cancellationToken)`.
  A `null` result → `Timeout`. Priority: `PRIORITY_HIGH_ACCURACY` for Precise,
  `PRIORITY_BALANCED_POWER_ACCURACY` for Approximate.
- `watch`: `requestLocationUpdates(LocationRequest.Builder(priority, interval_ms)
  .setMinUpdateDistanceMeters(…).build(), callback, Looper.getMainLooper())`;
  `removeLocationUpdates`. Pause and resume with the app's foreground: an
  `ActivityLifecycleCallbacks` counter of started activities, so the runtime contract isn't
  extended.
- Permission: `ACCESS_FINE_LOCATION` with `ACCESS_COARSE_LOCATION` (Precise; from Android 12 the
  dialog lets the user pick approximate), or `ACCESS_COARSE_LOCATION` alone, through a
  `TwinResult` with `RequestMultiplePermissions`. `precise` is whether FINE was granted.
  `NotAsked` vs `Denied` without a prompt: `shouldShowRequestPermissionRationale` plus a flag the
  adapter keeps in SharedPreferences once it has asked, since Android has no "not asked" state.
- Location off: `LocationManagerCompat.isLocationEnabled` → `ServicesOff`. (Play services'
  `SettingsClient` can show a "turn on location" dialog. That's a later addition, as
  `ask_to_turn_on`.)
- No Play services (`GoogleApiAvailability.isGooglePlayServicesAvailable`) → `Unavailable`. A
  fallback to the framework's `LocationManager.getCurrentLocation` (API 30+) is an open question.
- `open_settings`: `Settings.ACTION_APPLICATION_DETAILS_SETTINGS` with the package URI.

**iOS: Core Location**
- One `CLLocationManager`, created on the main thread (its delegate calls come on the thread that
  created it). The adapter is its `CLLocationManagerDelegate`.
- `permission`: `authorizationStatus` (`.notDetermined` → `NotAsked`, `.denied`/`.restricted` →
  `Denied`, `.authorizedWhenInUse`, `.authorizedAlways`) with `accuracyAuthorization`
  (`.reducedAccuracy` → `precise: false`). It's read on the main thread, so the adapter caches it,
  updated in `locationManagerDidChangeAuthorization`.
- `request_permission`: `requestWhenInUseAuthorization()`. The answer is the next
  `locationManagerDidChangeAuthorization` with a determined status.
- `current`: `requestLocation()` (one `didUpdateLocations` or `didFailWithError`), with the
  adapter's own timeout, and `desiredAccuracy` = `kCLLocationAccuracyBest` or
  `kCLLocationAccuracyReduced`. A cached `manager.location` younger than `max_age_ms` answers at
  once.
- `watch`: `startUpdatingLocation()` with `distanceFilter`; `stopUpdatingLocation()` when the last
  watch stops. iOS stops delivering when the app is suspended unless phase 2's background mode is
  on, which matches phase 1's promise. (iOS 17's `CLLocationUpdate.liveUpdates()` is the modern
  alternative; the delegate API covers iOS 17 and is simpler to bridge.)
- `CLError.denied` → `Denied`, `.locationUnknown` → keep waiting until the timeout (it's
  transient).
- `open_settings`: `UIApplication.openSettingsURLString`.

## Permissions, manifest, entitlements, store review

- Android manifest: `ACCESS_COARSE_LOCATION`, `ACCESS_FINE_LOCATION`.
- iOS: `ios-info = { NSLocationWhenInUseUsageDescription = "when-in-use-reason" }`, the app's
  `[location] when-in-use-reason` in twinui.toml.
- Store review: both stores reject vague reasons. Play's Data safety form and Apple's privacy labels
  must list location if the app sends it anywhere; the reference page says so.

Phase 2 adds:
- Android: `ACCESS_BACKGROUND_LOCATION`, asked separately *after* while-in-use. From Android 11
  that's a trip to the settings page, not a dialog. Play requires a declaration form and a video
  for background location. Updates in the background run in a foreground service of type
  `location` (`FOREGROUND_SERVICE_LOCATION` from Android 14), with a notification the user sees.
  twinui-notifications' `OngoingService` is the model.
- iOS: `NSLocationAlwaysAndWhenInUseUsageDescription` (`ios-info`), `UIBackgroundModes` =
  `location` (G1), `allowsBackgroundLocationUpdates = true`, and on iOS 17+ a
  `CLBackgroundActivitySession` to keep updates going. A temporary precise-location request
  (`requestTemporaryFullAccuracyAuthorization(withPurposeKey:)`) needs
  `NSLocationTemporaryUsageDescriptionDictionary`, a dictionary (G1).

## Threading and lifecycle

- `permission()` is synchronous: Android's `checkSelfPermission` is cheap; iOS reads the cached
  value.
- Every platform call posts to the main thread; fixes come back on it (Android's main Looper, the
  iOS delegate), and Rust forwards them through `on_main`.
- Phase 1 pauses updates in the background on both, so "while the app is in front" means the same
  on both.
- Process death: watches die with it; a screen that wants updates starts them again in `on_start`.
  A `current` in flight is lost (the screen asks again).
- The permission prompt pauses the screen (`on_pause` / `on_resume`), as docs/how-it-works.md's
  lifecycle table says.

## What differs between platforms, and how the API shows it

| | Android | iOS | API |
|---|---|---|---|
| "Not asked" | not a system state | `.notDetermined` | tracked by the Android adapter |
| Interval | yes | no (distance only) | `interval_ms` is a hint, documented |
| No location provider | phones without Play services | never | `Unavailable` |
| Approximate | coarse ~ 1–3 km | reduced, ~ several km | "about a kilometre or more", documented |
| Background | phase 2: service + notification | phase 2: blue indicator | phase 2 |

## Test plan

- **Unit tests**: `current` answers once, on the UI thread, after returning; `watch` delivers
  several fixes and stops on drop (the fake sees `stop_updates`); `Denied` ends a watch; no platform
  → `Unavailable` and `NotAsked`; `request_permission` with the answer from another thread.
- **Example screen**: permission status, "Where am I?" (`current`), a Toggle that holds a watch,
  the last fix and a count of fixes (`id: location-fix`, `location-count`).
- **Maestro flow** `location.yaml`: `launchApp` with `clearState: true`; tap "Where am I?"; the
  system prompt appears (Android's "While using the app", iOS's "Allow While Using App"); tap it;
  `setLocation` to a known place; assert the coordinates on screen. Then the watch: `setLocation`
  twice, and assert the count went up. Maestro's `setLocation` works on both the emulator and the
  simulator; `adb emu geo fix <lon> <lat>` (longitude first) and `xcrun simctl location <udid> set
  <lat>,<lon>` are the manual equivalents.
- **Denied path**: `launchApp: permissions: { location: deny }`; tap "Where am I?" → the status
  shows `Denied` without a prompt.
- **Real device**: approximate accuracy and GPS behaviour indoors aren't testable on the
  emulator. Not needed for acceptance.

## Acceptance criteria (phase 1)

- [ ] `request_permission` shows the system prompt only when called, and answers with the user's
      choice, including approximate on Android 12+ and iOS.
- [ ] `current` returns the emulator's or simulator's set location within the timeout; `Timeout`
      when none comes.
- [ ] `watch` delivers updates in the foreground, pauses in the background, resumes, and stops when
      the handle is dropped (no more callbacks, the platform's updates removed).
- [ ] `ServicesOff` when location is off; `Denied` without a prompt after a refusal.
- [ ] The Info.plist reason comes from twinui.toml; a missing one is a build error naming the key.
- [ ] Unit tests, example, flow, reference page, CHANGELOG per the definition of done.

## Open questions

- A `LocationManager` fallback for Android phones without Play services (phase 1 answers
  `Unavailable`)?
- Where `open_settings` lives (above).
