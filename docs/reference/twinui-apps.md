# twinui-apps

The other apps on the phone: whether one is installed, its name, the apps with a launcher icon,
and starting one. **Android only**: iOS can't list or start other apps by id, so there every call
answers `AppsError::Unavailable` (or None, or an empty list).

## Setting it up

No twinui.toml keys. The crate's manifest declares a `<queries>` intent for launcher activities
(Android 11+ package visibility), so every app with a launcher icon is visible without
`QUERY_ALL_PACKAGES`. An app without one reads as not installed.

## The API

| | |
|---|---|
| `installed(package) -> Option<InstalledApp>` | `package_name` and `label` (the launcher's name) |
| `label(package) -> Option<String>` | the name alone |
| `launcher_apps() -> Vec<InstalledApp>` | every launcher app, this one included, sorted by label |
| `launch(package) -> Result<(), AppsError>` | its launcher activity in a new task (`getLaunchIntentForPackage`) |
| `view(url, package) -> Result<(), AppsError>` | `ACTION_VIEW` in a new task, restricted to `package` when given |

Errors: `NotFound` (no app, no launcher activity, nothing handles the link), `Denied`,
`Unavailable`, `Failed { message }`.

## Starting from the background

Android lets a background app start an activity only with a bound accessibility service, the
assistant role or a visible window; otherwise it can drop the start without an error.
