# nijii on iOS: the first run (2026-11-06)

twinui on the owner's Mac: macOS 27.2, Xcode 26.4, iOS 26.4 simulators (iPhone 17 Pro). The KMP app
is `main` at 9fb6bff. "Goldens" are nijii-rust's `spec/goldens/ios`, which the hand-written apps are
held to.

## What couldn't run

**XCTest doesn't start on this Mac, so nothing has tapped a generated screen.** macOS 27.2 refuses
to load Xcode 26.4's DTServiceHub:

```
AMFI: …/DTServiceHub: code signature validation failed fatally … dynamic: com.apple.DTServiceHub
disallowed without correct com.apple.private.amfi.version-restriction entitlement version
```

Maestro stops at `iOS driver not ready in time`, and agent-device's taps at `Runner did not accept
connection: this Xcode cannot start its simulator service on this macOS`. The fix is an Xcode as new
as macOS (Command Line Tools 27.2 are on offer, so Xcode 27.2 exists); Xcode needs an Apple ID, and
the Mac's Actions runner builds with it too, so that's the owner's. Then:

```sh
SIM=<udid> scripts/nijii-flows-ios     # nijii's 14 flows, unchanged, on the Mac
```

**Maestro: 0 of 14 flows have run.** One was tried (`onboarding`); it failed in the driver, before
the app.

Everything below was reached without a tap: `agent-device open <app> <link>`, its snapshots and
screenshots, and a debug link on the Mac's build copy (never committed) that called each screen's
model from Rust. So what's proven is rendering, lifecycle, capabilities and the accessibility tree,
not touch.

## What the run found

Every one of these passed the Linux checks and on Android. Fixed unless it says otherwise.

| Found | Effect |
|---|---|
| The generated project built x86_64 too, and a catalog of images failed on XcodeGen's `AppIcon` | no app linked; the gallery didn't build |
| A Text's state-chosen weight under a theme style was SwiftUI's, twinFont takes UIKit's | nijii's Welcome and Settings didn't compile |
| A system navigation bar on every pushed screen | two back buttons, each screen 40 pt down |
| `enabled: false` with an `action:` sat inside the tap's Button | by reading, it didn't stop a tap (nothing can tap here); VoiceOver read the button as usable |
| A container's ID overwrote its children's | `emergency-back` and `emergency-title` gone, which the flows tap |
| An Icon's `size:` was a font size | every symbol too big; the Role chips on a third line |
| A multi-line field's placeholder cut off | `white sneak…` |
| A Modal centered on the safe area, and VoiceOver could leave it | 15 pt low; the screen behind it reachable |
| A Modal in a Modal-rooted component's slot drew twice | twice, by a test |
| A row too wide for the screen widened the whole page | the gallery shifted 47 pt off the left edge |
| No keyboard dismissal on a Scroll | a phone pad had no way out, and nijii's flows swipe it away |
| `geo:` links don't exist on iOS | **"open in Maps" did nothing**, with nothing on the screen |
| An HStack shared its width out, where a Compose Row gives `fill` the rest | a natural Text wrapped beside a `fill`: the 911 sheet's phone number on two lines |
| No `log` backend; a panic's line only on stderr | on a phone, a crash said nothing |

Android had these too, so they were fixed afterwards in nijii's shared view code. That's proven on
Android and by the generated Swift; the iOS app hasn't been run since:

- The Date of Birth field in Profile drew its default border inside its row (a line on each side).
- The contact form's Name and Phone had no ` *`, which the goldens do.
- `home-profile` had no accessibility label, and Home's tiles read their emoji. Here twinui goes past
  KMP, which has no label on `home-profile` and reads the emoji on both platforms. `home-profile` says
  `profile:screenTitle`, and its tap now covers the pencil too, as KMP's does.

## The checks

| Check | | Evidence |
|---|---|---|
| `.twinTappable`: test IDs | proven | every one of the goldens' 118 IDs found, on all 16 states |
| `.twinTappable`: VoiceOver labels | proven, `home-profile` not since its fix | one Button per tappable, its words as the label; `home-profile` above |
| `.twinTappable`: `enabled` | fixed | the tree reads Continue as disabled; the tap itself isn't proven |
| `.twinTappable`: nested, List rows | not proven by touch | Places' card, Edit and maps are three elements with their own IDs and bounds; which one a finger hits needs XCTest |
| Component functions, slots, the overlay | proven, fixed | they compile and draw (the Leave dialog); the double draw above |
| A Modal in a `for` | proven | a compile error, written there or as a component's root; tests |
| Dial, SMS, open | proven | `tel:` answers false → "Can't Place Calls"; a text → the error modal; `geo:` → Maps |
| TwinLanguage | proven | English ↔ Spanish live on Settings, Home and Contacts' rows, and kept across a relaunch |
| TwinFont, Dynamic Type, `max_scale` | proven, one gap | XXXL and AX5 screens; the countdown stops at 1.3×. At AX5 a Modal's message truncates, and `lines: 1` text is cut as written |
| iCloud exclusion | proven | below |
| Notifications | proven but for the banner and its tap | below |
| Tasks, main thread | proven | below; `twinui::task::spawn` in feed needs a tap |

**iCloud.** Read with `URLResourceValues` by a binary built for the simulator and run inside it
(the Mac's own Foundation says true for everything under CoreSimulator): Documents and Application
Support `true`, Library and tmp `false`. With `backup = true` over the same install, both `false`.
They're set first thing in `TwinApp.init`, before `start`.

**Notifications.** Provisional authorization on the build copy, as nothing can tap Allow, so nothing
was shown as a banner.

- Leaving the emergency screen, to another app or back to Home, arms both alerts: 576 s and 875 s, 25 s
  into a search, `.timeSensitive`.
- Delivered on time away from the app: due 19:37:35, delivered 19:37:35, then "Timer Expired" on Home.
- After `abort()` mid-search, a plain relaunch has both pending again: 545 s and 844 s. Coming back
  to the screen cancels them.
- A Release build shows the system's prompt on Home.
- Not proven: the banner, the time-sensitive entitlement on a signed build, tapping an alert.

**Main thread.** From a worker thread: `on_main` ran with `pthread_main_np() == 1`, and a navigation
push from that worker reached SwiftUI.

## Against KMP

**Screens.** All 16 states in the goldens' three modes. Pixels differing (any channel > 8), outside
the status bar and home indicator:

| | median | worst | test IDs |
|---|---|---|---|
| Light | 5.5% | 10.1% (readout) | 118 of 118 |
| Dark | 5.6% | 17.7% (readout) | 118 of 118 |
| XXXL | 11.2% | 20.3% (emergency-expired) | 112 of 112 |

An element's bounds differ from the goldens by a median of 1.7 pt: 85 of 118 within 3 pt, 101
within 8 pt. Most of the 17 beyond that are where the ID sits, not a move: on the text where the
golden's fills the row (`contacts-item-0-name`, 133 pt; `emergency-progress`, 100 pt), or on a
field's text area (`emergency-wearing-input`, the contact form's address and notes).

What the rest is:

- **Fractional layout.** RN rounds to whole points, SwiftUI doesn't, and the 1-2 pt add up down a
  long screen. It's why the long states are the worst: one shifted line of text differs everywhere.
  Readout is worse in dark than in light at the same offsets; that wasn't traced further.
- **Line heights.** `TwinFont` adds the spare height around the line; RN and KMP's RNText raise the
  baseline, so text sits up to 2 pt away and a caption wraps a word earlier.
- **Icons.** SF Symbols fill their box where RN's icon font has inner padding, so they're heavier.
- **XXXL.** twinui scales by `UIFontMetrics` (D11a), KMP by RN's own multipliers, so Home's title
  wraps where KMP's doesn't. Nothing is clipped.
- **Places' empty state.** The button is 16 pt narrower and 24 pt higher (nijii's view, on both).

**Launch to real content.** 12 cold starts of each Release simulator build, in two alternating
rounds, from device screen recordings: the first changed frame after leaving Settings to the first
with Home's emergency card, by the video's own clock.

| | twinui | KMP |
|---|---|---|
| Median | **617 ms** | 657.5 ms |
| Range | 602–628 | 648–683 |

Twinui is about 40 ms ahead, consistently in both rounds. Both ran under the same notification
prompt, a system alert nothing could dismiss, and the recording's frame rate is uneven, so trust the
difference to about one frame (17 ms), not more. A simulator, not a phone.

**Size.** Release, arm64 device, `ARCHS=arm64 CODE_SIGNING_ALLOWED=NO`, as rust-core.md measured it:

| | twinui today | twinui, nijii-core's profile | KMP |
|---|---|---|---|
| Zipped IPA, unsigned | 6.05 MB | **5.27 MB** | 5.40 MB |
| `.app`, installed | 19.4 MB | **16.7 MB** | 18.3 MB |
| Executable | 18.6 MB | 15.9 MB | 17.5 MB |
| Rust static library | 17.3 MB | 9.6 MB | |

"nijii-core's profile" is `opt-level = "z"`, fat LTO, one codegen unit, `panic = "abort"`, through
environment variables; examples/nijii ships thin LTO today, and that one change takes it from 12%
bigger than KMP to 2.5% smaller. It wasn't changed here: it slows Rust's code and moves Android's
numbers.

## Not done

- The flows, and any tap (above). `twinui run ios`.
- A real phone, or a signed build.
- Text entry: the keyboard, and what's on screen with it up.
- KMP wasn't driven through the states here (the same problem): the screens are compared with the
  goldens it's held to, and only its launch and size were measured directly.
