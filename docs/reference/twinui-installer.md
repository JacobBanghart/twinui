# twinui-installer

Install an APK from Rust: an app updating itself, or installing another app, through
`PackageInstaller` sessions. Android only (iOS can't; with no adapter, `install` answers
`Failed { failure: Unavailable }`).

## API

```rust
pub enum InstallStatus { PendingUserAction, Installed, Failed { failure: InstallFailure } }
pub enum InstallFailure { Denied, Cancelled, Unavailable, Busy, Invalid { message }, Conflict { message },
                          Incompatible { message }, Storage { message }, Failed { message } }
pub fn install(apk: &str, updates: impl FnMut(InstallStatus) + Send + 'static);
pub fn can_install() -> bool;            // "Install unknown apps" is on for this app
pub fn open_install_settings() -> bool;  // that switch's page
pub fn failure_from_status(status: i32, message: String) -> InstallFailure;
```

## Silent updates

Every session asks `setRequireUserAction(USER_ACTION_NOT_REQUIRED)` (API 31+). Android honours it
when this app is the installer of record of the app it updates, or the app updates itself, and it
holds `UPDATE_PACKAGES_WITHOUT_USER_ACTION` (declared here). Measured on API 36
(~/github/.vma-evidence/P3/b/installer/):

- A new app: 3 taps the first time (Settings in Android's "not allowed" dialog → "Allow from this
  source" → Install); 1 (Install) once the switch is on. Rust hears `PendingUserAction`, then
  `Installed`.
- Its update: no tap, `Installed` ~0.3 s after the commit.
- The app updating itself (first installed by adb), with the switch on: no tap. The process is
  killed and replaced; nothing answers in the old process.
- **Throttle:** a second silent update of the same app within ~30 s asks for a tap.

## Permissions and store

`REQUEST_INSTALL_PACKAGES` (Play restricts it to apps whose core purpose is installing packages:
fine for a sideloaded app, a policy question for Play), `UPDATE_PACKAGES_WITHOUT_USER_ACTION`
(normal). A receiver, not exported, gets each session's status.

## Lifecycle

Status arrives while the process lives. A self-update ends the process on success; the new
version starts when next opened (the receiver also wakes it for the final status).
