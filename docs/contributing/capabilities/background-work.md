# Background work: `twinui-background`

**Size:** M after G1 (Android M, iOS M). **Depends on:** G1 (the Info.plist's task identifiers and
background modes). **Pairs with:** secure storage (a sync job's token is `AfterFirstUnlock`),
twinui-http.

## Goal

The app runs a piece of Rust (sync, upload a queued report, clean a cache) while it isn't open, at
a time the system chooses, under conditions it asks for (network, charging). The app learns
nothing more than the system gives, and the API promises no more than the stricter platform.

What this is not: work that must finish while the user waits (that's `twinui::task`), alerts at a
time (twinui-notifications), or a long download that must survive suspension (iOS background
URLSession). N2 decided that last one isn't needed.

## What each platform guarantees

| | iOS `BGAppRefreshTask` | iOS `BGProcessingTask` | Android WorkManager |
|---|---|---|---|
| When it runs | when iOS decides, based on how the user uses the app; `earliestBeginDate` is only a lower bound; **it may never run** | when the phone is idle, often overnight; can require external power and network | once its constraints hold and `setInitialDelay` has passed; Doze and the App Standby Bucket defer it, but it does run |
| Time per run | about 30 seconds | minutes, until `expirationHandler` | up to 10 minutes, then stopped and retried |
| Repeats | no: re-submit from the handler | no | `PeriodicWorkRequest`, at least 15 minutes apart |
| After a reboot | kept | kept | kept (WorkManager reschedules) |
| After the user force-quits | not until the app is opened again | the same | a force stop cancels it until the next launch |
| User switch | Settings › Background App Refresh, per app and global; Low Power Mode | — | battery restrictions ("Restricted" bucket) |
| Simulator/emulator | `BGTaskScheduler` doesn't run on the simulator (as far as we know: `submit` fails `unavailable`) | the same | works |

So the API's promise is: **"at some point after `earliest`, perhaps never on iOS; a short job gets
30 seconds, a long one a few minutes."**

## Proposed Rust API

```rust
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct BackgroundJob {
    /// One of twinui.toml's [background] jobs.
    pub name: String,
    /// Not before this long from now.
    pub earliest_in_ms: u64,
    pub needs_network: bool,
    pub needs_charging: bool,
    /// A long job (iOS BGProcessingTask, minutes) or a short one (BGAppRefreshTask, 30 s).
    pub long: bool,
    /// Run again this long after each run (the crate re-submits on iOS; Android's periodic work,
    /// at least 15 minutes). None: once.
    pub repeat_every_ms: Option<u64>,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum BackgroundError {
    /// Not in twinui.toml's [background] jobs.
    NotDeclared { name: String },
    /// iOS: too many pending (one refresh and ten processing tasks per app).
    TooMany,
    /// The user turned background refresh off (iOS backgroundRefreshStatus), the simulator, or no
    /// platform installed.
    Unavailable,
    Failed { message: String },
}

#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq)]
pub enum BackgroundOutcome { Done, Retry, Failed }

/// One run of a job, handed to the handler. Finish it when the work is done; dropping it unfinished
/// is `Failed`.
pub struct BackgroundRun { /* run id */ }
impl BackgroundRun {
    pub fn name(&self) -> &str;
    /// When the platform will stop it (ms since the epoch): conservative, 25 s after the start for
    /// a short job.
    pub fn deadline_ms(&self) -> i64;
    /// Whether the platform has asked it to stop (expirationHandler, onStopped).
    pub fn expired(&self) -> bool;
    pub fn finish(self, outcome: BackgroundOutcome);
}

/// The work for `name`. Set in twinui.toml's `start`, so it's there when the system starts the app
/// for a run. A run that comes before its handler waits for it, until its deadline.
pub fn on_run(name: &str, handler: impl Fn(BackgroundRun) + Send + Sync + 'static);
/// Schedules `job`, replacing one of the same name.
pub fn schedule(job: BackgroundJob) -> Result<(), BackgroundError>;
pub fn cancel(name: &str);

#[uniffi::export(with_foreign)]
pub trait BackgroundPlatform: Send + Sync {
    fn submit(&self, job: BackgroundJob) -> Option<BackgroundError>;
    fn cancel(&self, name: String);
    fn finished(&self, run_id: u64, outcome: BackgroundOutcome);
}
#[uniffi::export] pub fn install_background_platform(platform: Arc<dyn BackgroundPlatform>);
#[uniffi::export] pub fn background_started(name: String, run_id: u64, deadline_ms: i64);
#[uniffi::export] pub fn background_expired(run_id: u64);
```

**The handler runs on a background thread, not the UI thread.** That's the exception the guide
allows, and the docs say why: there may be no screen, and the work may block. It can use
`twinui::task::blocking`, twinui-http, the app's database, and `…Model::shared().update(…)` if a
screen's model exists in this process.

## Platform implementations

**Android: WorkManager** (`androidx.work:work-runtime`, pinned)
- `schedule`: `OneTimeWorkRequestBuilder<TwinWorker>()` or `PeriodicWorkRequestBuilder`, with
  `Constraints` (`NetworkType.CONNECTED`, `setRequiresCharging`), `setInitialDelay`,
  `setInputData(name)`, then `enqueueUniqueWork(name, REPLACE, …)` or
  `enqueueUniquePeriodicWork(name, UPDATE, …)`.
- `TwinWorker : ListenableWorker`. `startWork()` returns a future (`CallbackToFutureAdapter` from
  `androidx.concurrent:concurrent-futures`). It calls `background_started` through
  `TwinStart.afterStart`, because the app's `start` registers the handlers. The future completes
  when Rust calls `finished`: `Result.success()`, `retry()`, `failure()`. `onStopped()` →
  `background_expired`.
- A system start of the process for a worker runs `TwinApplication.onCreate` first: Rust is loaded
  and capabilities are installed (the guide, Rule 6).
- Declared names reach the adapter through a manifest `<meta-data>` placeholder from twinui.toml
  (`[background] jobs`). The adapter answers `NotDeclared` for others, so both platforms refuse an
  undeclared name alike.

**iOS: BGTaskScheduler**
- `install` (in `TwinApp.init`, before launch finishes, which Apple requires) registers a launch
  handler for each identifier in Info.plist's `BGTaskSchedulerPermittedIdentifiers`:
  `BGTaskScheduler.shared.register(forTaskWithIdentifier:using: nil, launchHandler:)`. Identifiers
  are `<bundle id>.<name>`.
- The launch handler sets `task.expirationHandler` (→ `background_expired`) and calls
  `background_started` (through `TwinStart.afterStart` if the start runs in the background).
  Rust's `finished` → `task.setTaskCompleted(success: outcome == .done)`. `Retry` re-submits.
- `schedule`: `BGAppRefreshTaskRequest` or `BGProcessingTaskRequest(identifier:)` with
  `earliestBeginDate`, `requiresNetworkConnectivity`, `requiresExternalPower`, then
  `BGTaskScheduler.shared.submit(_:)`. Errors: `.unavailable` → `Unavailable`,
  `.tooManyPendingTaskRequests` → `TooMany`, `.notPermitted` → `NotDeclared`.
- Repeats: Rust re-submits after each finished run with `earliest_in_ms = repeat_every_ms`.
- `UIApplication.shared.backgroundRefreshStatus == .denied` → `schedule` answers `Unavailable`.
- (iOS 26's `BGContinuedProcessingTask`, for work the user started and watches, is a different
  thing: a later addition, if wanted.)

## Permissions, manifest, entitlements, store review

- twinui.toml `[background] jobs = "sync cleanup"`. A space-separated string fits today's
  placeholders; a TOML array needs G1's list support. The CLI checks the names: lower-case, digits,
  `-`.
- iOS (**G1**): `BGTaskSchedulerPermittedIdentifiers` = each `<bundle id>.<name>`, and
  `UIBackgroundModes` with `fetch` (short jobs) and `processing` (long ones).
- Android: nothing beyond WorkManager's own manifest (it merges `RECEIVE_BOOT_COMPLETED`,
  `WAKE_LOCK` and its services).
- Store review: nothing specific. Doing background work the app doesn't need costs battery, and
  App Review asks about `UIBackgroundModes` the app can't justify.

## Threading and lifecycle

- `schedule` and `cancel` are quick system calls, fine on the UI thread.
- A run starts on a WorkManager executor thread (Android) or the scheduler's background queue
  (iOS). Rust calls the handler there, after the app's start.
- A handler that never calls `finish` is stopped at the deadline: Android's 10 minutes, iOS's
  expiration. `BackgroundRun`'s `Drop` finishes as `Failed` if the handler lets it go.
- `expired()` turns true when the platform asks. The handler should check it between steps and
  `finish(Retry)`.
- Process death in the middle: the platform treats the run as stopped. WorkManager retries; iOS
  waits for the next submit, which the crate re-makes at the next launch for repeating jobs. To do
  that, the adapter keeps the jobs it has scheduled (UserDefaults).

## What differs between platforms, and how the API shows it

The table above. In the API: `long` picks the iOS task type and is a hint on Android;
`repeat_every_ms` is at least 15 minutes on Android and re-submission on iOS; `deadline_ms` is the
conservative shared figure; `Unavailable` covers iOS's user switch. The reference page carries the
table: an app author needs it more than the signatures.

## Test plan

- **Unit tests**: `schedule` refuses undeclared names (the fake platform says `NotDeclared`); a run
  calls the handler on a non-UI thread with the right name; a run before `on_run` waits, then runs;
  dropping a run unfinished reports `Failed`; `expired()` follows `background_expired`; a repeating
  job re-submits on finish (the iOS path, driven through the fake).
- **Example screen**: "Schedule sync in 15 min" and "Schedule long job", a list of the last runs
  (name, time, outcome) persisted by the example in its data dir, so a run that happened while the
  app was closed shows next time (`id: bg-runs`).
- **Android, on the emulator**, by a script around the flow (Maestro can't run adb): schedule from
  the example; `adb shell am kill <package>` (the process is gone, not force-stopped); force the run
  with `adb shell cmd jobscheduler run -f <package> <job id>` (WorkManager uses JobScheduler; the
  id is in `adb shell dumpsys jobscheduler`); launch, and the flow asserts the run in the list.
  `adb shell am broadcast -a androidx.work.diagnostics.REQUEST_DIAGNOSTICS -p <package>` dumps
  WorkManager's state to logcat when something's off.
- **iOS needs a device**: run from Xcode, pause, and in the debugger
  `e -l objc -- (void)[[BGTaskScheduler sharedScheduler] _simulateLaunchForTaskWithIdentifier:@"<bundle id>.sync"]`
  (Apple's documented technique for development), then
  `_simulateExpirationForTaskWithIdentifier:` for the expiry path. Until the owner's Mac and a
  device are available, the iOS adapter is checked by reading and by `scripts/swift-check-linux`.
  Say so in the PR.

## Acceptance criteria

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
