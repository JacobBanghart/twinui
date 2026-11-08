# Share sheet: `twinui-share`

**Size:** S. **Depends on:** nothing. **Suggested first:** the smallest one, with no permission, no
SDK and no CLI change. It's a good first capability for learning the layout
([../capabilities.md](../capabilities.md)).

## Goal

The user taps Share and gets the platform's share sheet with the app's text, link or files, and
picks where they go (Messages, Mail, a chat app, Files, Copy). The app learns whether something
was chosen, where the platform says.

## Proposed Rust API

```rust
/// What to share. At least one of `text`, `url`, `files`.
#[derive(uniffi::Record, Clone, Debug, PartialEq, Default)]
pub struct ShareItem {
    pub text: Option<String>,
    pub url: Option<String>,
    /// Files in the app's data directory (twinui::platform::data_dir()) or its cache. Shared
    /// read-only, for as long as the target needs them.
    pub files: Vec<SharedFile>,
    /// The subject line where a target has one (Mail). Android's EXTRA_SUBJECT; iOS's
    /// UIActivityItemSource subject.
    pub subject: Option<String>,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct SharedFile {
    /// An absolute path.
    pub path: String,
    /// "image/jpeg", "application/pdf", "text/plain". Android needs it to pick the targets; iOS
    /// reads the file's extension instead.
    pub mime_type: String,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum ShareOutcome {
    /// The user chose a target. `target` is the platform's name for it where it says: iOS's
    /// activity type ("com.apple.UIKit.activity.Message"), Android's chosen component's package.
    Shared { target: Option<String> },
    /// The sheet closed and the platform didn't say whether anything was chosen. Android, when
    /// the chooser reports no choice. That's a dismissal, or a target it doesn't report (its own
    /// Copy action).
    HandedOff,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum ShareError {
    Cancelled,          // iOS: the user dismissed the sheet
    Busy,               // a sheet from an earlier call is still up
    Unavailable,        // no platform installed; no activity/window to present from
    /// A file that isn't there, or outside the directories that can be shared.
    NotShareable { path: String },
    Failed { message: String },
}

/// Shows the share sheet. `answer` runs on the UI thread, outside any action, never before this
/// returns.
pub fn share(item: ShareItem, answer: impl FnOnce(Result<ShareOutcome, ShareError>) + Send + 'static);

/// The trait the adapters implement.
#[uniffi::export(with_foreign)]
pub trait SharePlatform: Send + Sync {
    /// Shows the sheet; the answer comes back through `share_finished(id, …)`.
    fn show_share_sheet(&self, id: u64, item: ShareItem);
}
#[uniffi::export] pub fn install_share_platform(platform: Arc<dyn SharePlatform>);
#[uniffi::export] pub fn share_finished(id: u64, outcome: ShareOutcome);
#[uniffi::export] pub fn share_failed(id: u64, error: ShareError);
```

Rust checks before calling the platform: something to share (else `Failed`), each file exists
and lies under `data_dir()` or the cache (else `NotShareable`), one sheet at a time (else
`Busy`). Answers are keyed by `id`, as twinui-links' `OPENING`.

## Platform implementations

**Android**
- `Intent.ACTION_SEND` (one file or none) or `ACTION_SEND_MULTIPLE` (several), with
  `EXTRA_TEXT` (text, then the URL on its own line), `EXTRA_SUBJECT`, and `EXTRA_STREAM` /
  `ClipData` with content URIs, `FLAG_GRANT_READ_URI_PERMISSION`. The type is the file's MIME,
  the common prefix for several (`image/*`), or `*/*` when they differ, and `text/plain` without
  files.
- Files through `androidx.core.content.FileProvider` (in androidx.core, which every capability
  module already has). Authority `${applicationId}.twinui.share`, with `res/xml/twinui_share_paths.xml`
  naming `<files-path name="files" path="." />` and `<cache-path name="cache" path="." />`.
  `FileProvider.getUriForFile` throws for anything else: map it to `NotShareable`.
- `Intent.createChooser(target, null, pendingIntent.intentSender)`. The `PendingIntent` targets a
  not-exported receiver in this crate, which reads `Intent.EXTRA_CHOSEN_COMPONENT`, so the
  adapter learns the chosen target (API 22+). Launch through a `TwinResult` with
  `StartActivityForResult`: its result is "the chooser closed". If the choice broadcast came
  before it, answer `Shared`; otherwise wait a short grace period (the broadcast and the result
  aren't ordered, so measure it: start at 500 ms), then answer `HandedOff`.
- `PendingIntent.FLAG_IMMUTABLE` is required from Android 12, but the chooser has to fill in
  the chosen component, so this one needs `FLAG_MUTABLE`, with an explicit component.
  Check this against the current `createChooser` docs when you build it.

**iOS**
- `UIActivityViewController(activityItems:applicationActivities:)` with the text as `String`, the
  URL as `URL`, and each file as a file `URL`. The subject comes from a `UIActivityItemSource`
  whose `activityViewController(_:subjectForActivityType:)` returns it.
- `completionWithItemsHandler`: `completed == true` → `Shared { target: activityType?.rawValue }`;
  `false` with no error → `Cancelled`; an error → `Failed`.
- Present from the top view controller (the same walk as TwinContacts.swift). **On iPad it's a
  popover and must have an anchor**, or UIKit raises: set
  `popoverPresentationController.sourceView` to the root view, `sourceRect` to its centre and
  `permittedArrowDirections = []`.
- Exclude `.saveToCameraRoll`: offering it needs `NSPhotoLibraryAddUsageDescription`, and iOS
  terminates an app that saves to Photos without one. `ios-info` keys are required, so including it
  would make every app give a reason. Add it later behind an optional setting (a small CLI change:
  optional `ios-info` keys).

## Permissions, manifest, entitlements, store review

- Android: no permission. The manifest adds the `<provider>` (FileProvider, not exported,
  `grantUriPermissions="true"`) and the choice receiver (not exported).
- iOS: none, with `.saveToCameraRoll` excluded (above).
- Store review: nothing specific.

## Threading and lifecycle

- `show_share_sheet` posts to the main thread on both platforms and returns.
- Checking files is a `stat` per file, done in Rust before the call: fine on the UI thread for a
  handful. Don't copy files: share them where they are.
- Process death while the sheet is up (Android killed the app behind a chat app): the answer is
  lost with Rust's state, which is acceptable for a share. Say so in the doc.
- Rotation on Android: `TwinResult` delivers the chooser's result to the recreated activity.

## What differs between platforms, and how the API shows it

| | Android | iOS | API |
|---|---|---|---|
| Dismissed | not reported | `completed == false` | `HandedOff` vs `Err(Cancelled)` |
| Target's name | the chosen package | the activity type | `target: Option<String>`; compare only within one platform |
| Text and link | one EXTRA_TEXT | two items | documented; most targets show both |
| MIME type | needed | ignored | `mime_type` documented as Android's |

## Test plan

- **Unit tests** (fake `SharePlatform`): an empty item fails; a missing file → `NotShareable`; a
  path outside data_dir/cache → `NotShareable`; a second share while one is open → `Busy`; the
  answer comes after `share` returns and after `settle()`; no platform → `Unavailable`. Tests that
  need `data_dir()` call `twinui::platform::platform_started` first, as its doc says.
- **Example screen** (in the shared capabilities example): "Share text", "Share a file" (writes
  `share-test.txt` in the data dir first), and a status line with the outcome
  (`id: share-status`).
- **Maestro flow** `share.yaml`: tap Share text; assert the sheet is up (the chooser's title on
  Android, the sheet's Copy action on iOS); dismiss with Back (Android) or Close (iOS); assert the
  status reads `HandedOff` (Android) or `Cancelled` (iOS). Then share again, choose Copy, tap a
  TextField on the example screen, `pasteText`, and assert the text arrived. That proves the
  content, not only that a sheet appeared.
- **Real device:** the iPad popover anchor. A simulator iPad is enough (no account needed).

## Acceptance criteria

- [ ] `share` with text, a URL, one file and three files shows the platform's sheet on both.
- [ ] A file from `data_dir()` opens in the target (Files on iOS, a viewer on Android).
- [ ] A file outside data_dir/cache → `NotShareable`, without a sheet.
- [ ] iOS: dismissed → `Err(Cancelled)`; Copy → `Shared { target: Some("com.apple.UIKit.activity.CopyToPasteboard") }`.
- [ ] Android: a chosen app → `Shared { target: Some(package) }`; dismissed → `HandedOff`.
- [ ] No crash on an iPad simulator.
- [ ] Unit tests, example, flow and docs per the definition of done.
