# nijii on iOS

twinui on the owner's Mac: macOS 27.2, iOS 26.4 simulators (iPhone 17 Pro). The KMP app is `main`
at 9fb6bff. "Goldens" are nijii-rust's `spec/goldens/ios`, which the hand-written apps are held to.

Two runs. The first (2026-11-06, Xcode 26.4) couldn't tap anything: macOS 27.2 refused that Xcode's
DTServiceHub (`AMFI: … com.apple.private.amfi.version-restriction entitlement version`), so XCTest,
Maestro and agent-device's taps never started. It proved rendering, lifecycle, capabilities and the
accessibility tree through `agent-device open <app> <link>`, snapshots, screenshots, and a debug link
on the Mac's build copy. The second (2026-11-07, Xcode 27.2) ran the flows and the touch items below.

## The flows

```sh
SIM=<udid> scripts/nijii-flows-ios     # nijii's 14 flows, unchanged, on the Mac
```

nijii's own Maestro flows, unchanged, on a Debug build (nijii's clock links are on in debuggable
builds). The first run of all 14: 9 passed. The 5 that failed were all twinui's, none the flows'
or nijii's views:

| Flow | Failed at | Cause |
|---|---|---|
| destinations | `Walked the river path every morning` in the detail | a Modal's elements gone from XCTest's tree |
| emergency-catchup, emergency-countdown | `emergency-modal-leave-leave` | the same: the Leave dialog was just "End Emergency" |
| emergency-outcomes | `emergency-modal-leave-stay` | the same |
| profile-photo | `profile-photo` visible | a decorative picture's test ID gone from XCTest's tree |

With the fixes, **14 of 14 pass** (seconds, one run, the whole set):

| flow | result | s |
|---|---|---|
| alerts-and-calls | pass | 46 |
| contacts-import | pass | 33 |
| contacts | pass | 51 |
| destinations | pass | 59 |
| emergency-catchup | pass | 50 |
| emergency-countdown | pass | 40 |
| emergency-outcomes | pass | 39 |
| emergency-resume | pass | 42 |
| onboarding | pass | 54 |
| profile-photo | pass | 38 |
| profile | pass | 57 |
| readout | pass | 38 |
| settings-dev-mode | pass | 26 |
| settings | pass | 33 |

The flows' iOS branches (written for nijii's RN app) all held: `hide-keyboard` drags the form down
into the keyboard, `open-link` confirms "Open in …?" (twinui's links open without it: the step is
optional), `call-unavailable` answers "Can't Place Calls", the photo picker's `Photo, …` and
`Choose`.

## Touch, through agent-device

On nijii-1 through agent-device (T3's device panel), on Debug builds unless it says Release.

| Item | | Evidence |
|---|---|---|
| Nested tappables | proven | Places' card is one Button with Edit and the address (maps) as Buttons inside it. A tap on Edit opens the form and not the detail; on the address, Maps (with the address); on the card's name, the detail |
| List rows | **fixed**, proven | Places' (and Contacts') rows are a TwinReorderable. A long press and drag on a card did nothing: the row's gesture lost to the card's Button. Now a drag reorders either way and opens nothing; taps as above |
| `enabled: false` | proven | onboarding's Name with the field empty: Continue reads `enabled=false` in the tree, and a tap at its center leaves the screen as it was. With a name, the same tap goes on to Photo |
| Text entry, keyboard | proven | typed into single-line and multi-line fields; the field scrolls to just above the keyboard (its text line shows; a multi-line box's lower edge is under it); Return closes a single-line field's keyboard; dragging the form down into the keyboard closes it (`.scrollDismissesKeyboard(.interactively)`: a drag that stops short of the keyboard doesn't) |
| Notification prompt, Allow | proven | a Release build, fresh install: after onboarding, the system's "Would Like to Send You Notifications" on Home; Allow |
| Banner, tap to the search | **fixed**, proven | with the clock link 20 s before "Time to Call 911", from the home screen: the banner (`TIME SENSITIVE`); a tap **crashed the app** (below). Now it opens the running search with its catch-up dialog, and Back goes to Home (one Emergency screen, not two). From a killed app too: the tap starts it on the search |
| Failed call | proven | Call 911 → "Can't Place Calls · This device can't make phone calls. Call 911 from a phone." → OK, back on the search |
| `task::spawn` from a tap (feed) | proven | Task shows Loading and the draft field takes typing meanwhile; page 1 lands; Twice ends "The server refused page 3" with page 1 kept; Task again lands page 4, and page 2 never shows |
| VoiceOver order, Home | proven | 8 stops: "Caring for", "Margaret Smith", then Buttons "Edit Profile", "Start Emergency Search, 15-minute guided timer with checklist", "Contacts, None added", "Places, Likely spots", "Emergency Info, 911 Script", "Settings". No emoji (they're inside their Buttons) |
| VoiceOver's activate, Home | proven | each of those six is one element with the button trait, and `accessibilityActivate()` (what VoiceOver's double tap calls) returns true and opens its screen |

The simulator has no VoiceOver. Order and activation are from a probe on the Mac's build copy, never
committed: a link that walks UIKit's accessibility tree from the key window as VoiceOver does
(`accessibilityElements`, in order, stopping at elements) and calls `accessibilityActivate()` on the
one with a given ID. So `.accessibilityLabel` on a `.twinTappable` Button keeps its activate action,
unlike Android before ec56ac8.

Whether a Modal keeps VoiceOver in it: Maestro's tree (XCTest's, which honours modal views as
VoiceOver does) with Places' detail up has the detail's 13 elements and nothing behind it.
agent-device's tree lists both.

## What the runs found

Every one of these passed the Linux checks and on Android. Fixed unless it says otherwise. The
first run's, then the second's.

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
| `.isModal` on a Modal's ZStack went to every element in it, and only the last was kept | XCTest saw nijii's Leave dialog as "End Emergency" alone, Places' detail as nothing: 4 flows failed |
| A decorative Icon, Image or Photo is `.accessibilityHidden`, which takes its test ID too | `profile-photo` not found: 1 flow failed |
| The notification delegate's `async` methods ran off the main thread, and UIKit finished a tapped notification's response there | **tapping an alert crashed the app**: "Call must be made on main thread" |
| A reorderable row's long press was a `.gesture`, which loses to a Button in the row | Places' and Contacts' cards couldn't be reordered |
| Not fixed: nijii's screen models outlive Delete Account | onboarding's Name shows the deleted name. nijii's view code, both platforms; left for whoever owns examples/nijii (lane-unnijii is moving it) |

Android had these too, so they were fixed afterwards in nijii's shared view code (on iOS since by
the flows and the trees above):

- The Date of Birth field in Profile drew its default border inside its row (a line on each side).
- The contact form's Name and Phone had no ` *`, which the goldens do.
- `home-profile` had no accessibility label, and Home's tiles read their emoji. Here twinui goes past
  KMP, which has no label on `home-profile` and reads the emoji on both platforms. `home-profile` says
  `profile:screenTitle`, and its tap now covers the pencil too, as KMP's does.

## The checks

| Check | | Evidence |
|---|---|---|
| `.twinTappable`: test IDs | proven | every one of the goldens' 118 IDs found, on all 16 states |
| `.twinTappable`: VoiceOver labels | proven | one Button per tappable, its words as the label; `home-profile` reads "Edit Profile" |
| `.twinTappable`: `enabled` | proven | above |
| `.twinTappable`: nested, List rows | proven, fixed | above |
| Component functions, slots, the overlay | proven, fixed | they compile and draw (the Leave dialog); the double draw above |
| A Modal in a `for` | proven | a compile error, written there or as a component's root; tests |
| Dial, SMS, open | proven | `tel:` answers false → "Can't Place Calls", by a tap too; a text → the error modal; `geo:` → Maps, by a tap on a place's address |
| TwinLanguage | proven | English ↔ Spanish live on Settings, Home and Contacts' rows, and kept across a relaunch |
| TwinFont, Dynamic Type, `max_scale` | proven, one gap | XXXL and AX5 screens; the countdown stops at 1.3×. At AX5 a Modal's message truncates, and `lines: 1` text is cut as written |
| iCloud exclusion | proven | below |
| Notifications | proven, fixed | below and above |
| Tasks, main thread | proven | below, and feed's by taps above |

**iCloud.** Read with `URLResourceValues` by a binary built for the simulator and run inside it
(the Mac's own Foundation says true for everything under CoreSimulator): Documents and Application
Support `true`, Library and tmp `false`. With `backup = true` over the same install, both `false`.
They're set first thing in `TwinApp.init`, before `start`.

**Notifications.** The first run's, on provisional authorization (nothing could tap Allow); the
prompt, the banner and its tap are above.

- Leaving the emergency screen, to another app or back to Home, arms both alerts: 576 s and 875 s, 25 s
  into a search, `.timeSensitive`.
- Delivered on time away from the app: due 19:37:35, delivered 19:37:35, then "Timer Expired" on Home.
- After `abort()` mid-search, a plain relaunch has both pending again: 545 s and 844 s. Coming back
  to the screen cancels them.
- A Release build shows the system's prompt on Home.
- Not proven: the time-sensitive entitlement on a signed build (the simulator's banner says `TIME SENSITIVE`).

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

- `twinui run ios`; `twinui build ios --release` (`--release` is Android's: the Release builds here
  were xcodebuild on the generated project).
- A real phone, a signed build, VoiceOver itself (the simulator has none: the probe above stands in).
- KMP wasn't driven through the states (the first run's problem): the screens are compared with the
  goldens it's held to, and only its launch and size were measured directly.

## Cold start, phase by phase (lane ios-start, 2026-11-07)

Release simulator builds on nijii-1 (iOS 26.4): twinui as nijii's app at e64e0d1 on this lane, KMP
as BackToSafety main 9fb6bff, both seeded the same (Margaret Smith, two contacts). In-app phases
from a probe (wall-clock marks against the kernel's process start time, local builds only), median
of 15 interleaved launches each; pre-main from Instruments' App Launch template. Scripts and data:
the lane's `target/ios-start/`.

| ms from process start | twinui (before the fix) | KMP |
|---|---|---|
| dyld, runtimes, static initializers (traced: 461 vs 470; static initializers 13.6 vs 22.8) | 352 | 352 |
| `App.init` | 16.1 | 6.3 |
| … `UITraitCollection.current` (UIKit's one-time setup, paid later anyway) | 7.2 | |
| … locale (`Bundle.preferredLocalizations`) 2.0, backup flag 1.2, first UniFFI call 0.05, capabilities 0.4 | 3.7 | |
| … nijii's `start()` (catalog: compiled in, nothing parsed; SQLite open, seed, settings) | 0.7 | |
| … notification delegate 1.9, analytics 0.2 (no key) | | 2.1 |
| Store and translations (KMP's AppModel, in the scene's first body: Kotlin/Native's first call 0.17, `openStore` 3.8, locale JSON 1.5) | | 5.6 |
| Window visible | 410 | 412 |
| Root view's body | 427 | 427 |
| KMP: a blank frame drawn | | 433 |
| Home's body (twinui: the store and model 0.07 ms before it) | 444 | 457 |
| `on_enter` (0.24 ms) / KMP's `load()` (8.1 ms, async) | 464 | 429–437 |
| First Home frame drawn | **494**, all content | 506, empty; content 528 |

twinui's own work before its first frame is about 5 ms. The rest is UIKit and SwiftUI: the
scene and window (~40 ms), the NavigationStack (~17 ms) and Home's layout and drawing (~50 ms),
the same in both apps. twinui had all of Home on screen 34 ms before KMP had its content.

**The fade is the system's.** Both apps fade in over ~250 ms: iOS's launch transition, from the
launch screen to the app's first frame. Nothing in the generated App or root animates. A 200 ms
sleep in `App.init` moved the video's first frame by +205 ms, so the fade starts at the app's own
first frame. KMP's first frame is that blank one, 60 ms before twinui's Home, so its fade
started first and its content arrived under it, while twinui's fade waited for Home. That was
lane ios-perf's result the same day (nijii 09875be on twinui 4b12641): first frame a tie, settled
Home 10 ms later than KMP's. Since 98831cf twinui's first frame is the theme's background alone
(the launch screen's color), and the NavigationStack and Home are built on the next turn, under
the fade. The first frame looks like the launch screen, so no empty Home shows.

**After the fix:** 50 launches per side, interleaved (5 batches × 10 ABBA pairs), the ios-perf
harness unchanged, the same seeding; bootstrap 95% CI of the difference of medians.

| ms from the launch command | twinui | KMP | twinui − KMP | 95% CI |
|---|---|---|---|---|
| (a) first non-blank frame | 517 | 527 | −10 | [−19, −4] |
| content shown | 526 | 532 | −7 | [−14, −0] |
| (c) settled Home | **718** | 774 | **−56** | [−65, −47] |

twinui settled first in all five batches (by 49–61 ms). From SpringBoard's first response, (c) is
−63 [−72, −55]. Two twinui recordings were glitches (settled before the launch command) and are
left out; with them in, the numbers move by less than 1 ms. analyze.py flags 25 twinui launches
with frames "with other content". All 37 such frames are the full Home at 27–38% of the fade,
before SpringBoard's zoom has ended: the window is still scaled, with its corners rounded, so the
pixels don't line up. Home now shows before the zoom finishes. KMP's flagged frames are its empty
Home, as before.

The Mac wasn't quiet: two other lanes' simulators were booted and the 1-minute load average was
2.6–8.2 (batch medians 3.1–4.8). A 56 ms difference is far outside that noise, which is ±10 ms.

**About the harness.** t0 is placed by the status-bar clock flip in the video. That flip renders
about 100 ms after its command, so every time in the table is about 100 ms earlier than the real
time after the launch command (the probe's marks against the same launches show it). Both apps
are shifted alike, so the differences hold.
