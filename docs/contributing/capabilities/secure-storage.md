# Secure storage: `twinui-secure`

**Size:** M. **Depends on:** nothing. **Needed by:** sign-in (refresh tokens), and any app that
keeps a secret (an API token, a database key).

## Goal

The app keeps small secrets (tokens, keys, a PIN's hash) encrypted at rest with a key the OS holds
in hardware where the phone has it, readable only by this app and only on this phone. They're gone
when the app is uninstalled, on both platforms.

## Proposed Rust API

```rust
/// When a stored value can be read.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Default)]
pub enum SecureAccess {
    /// From the first unlock after a restart until the phone shuts down: background work can
    /// read it (iOS kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly).
    #[default]
    AfterFirstUnlock,
    /// Only while the phone is unlocked (iOS kSecAttrAccessibleWhenUnlockedThisDeviceOnly;
    /// Android setUnlockedDeviceRequired, API 28+).
    WhenUnlocked,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum SecureError {
    /// The phone is locked and the value is `WhenUnlocked`, or it hasn't been unlocked since
    /// it started.
    Locked,
    /// The value was there but can't be read any more: its key is gone (a restore to another
    /// phone, a Keystore reset). It has been deleted; the app starts over (signs in again).
    Lost,
    /// A key that isn't 1–128 of `A-Z a-z 0-9 . _ -`.
    BadKey { key: String },
    Unavailable,
    Failed { message: String },
}

pub fn set(key: &str, value: &[u8], access: SecureAccess) -> Result<(), SecureError>;
pub fn get(key: &str) -> Result<Option<Vec<u8>>, SecureError>;
pub fn remove(key: &str) -> Result<(), SecureError>;
/// Everything this app stored.
pub fn clear() -> Result<(), SecureError>;

/// UTF-8 conveniences over set/get.
pub fn set_string(key: &str, value: &str, access: SecureAccess) -> Result<(), SecureError>;
pub fn get_string(key: &str) -> Result<Option<String>, SecureError>;

#[uniffi::export(with_foreign)]
pub trait SecurePlatform: Send + Sync {
    fn store(&self, key: String, value: Vec<u8>, access: SecureAccess) -> Result<(), SecureError>;
    fn load(&self, key: String) -> Result<Option<Vec<u8>>, SecureError>;
    fn delete(&self, key: String) -> Result<(), SecureError>;
    fn delete_all(&self) -> Result<(), SecureError>;
}
```

The trait's methods return `Result`, so `SecureError` derives `uniffi::Error` (not
`uniffi::Enum`; UniFFI makes an error enum a thrown exception in Kotlin and an `Error` in Swift),
and the adapters throw it. Check early that UniFFI 0.32's `with_foreign` traits carry a typed error
back from Kotlin and Swift as we expect. If not, the trait returns a small result record instead.
This is the one capability whose trait answers synchronously with an error. That fits the guide's
"synchronous only if bounded and fast" rule (see Threading). Rust validates keys before calling the
platform.

**Synchronous, on purpose.** A secret is usually read once at start (`start` in twinui.toml, or
`twinui::task::blocking`) and kept in memory. Callbacks for a few-millisecond read would make every
caller more complex. The acceptance criteria measure it: if a `get` on a mid-range phone (or the
emulator, failing a phone) takes more than 5 ms, this becomes callback-based before release.

## Platform implementations

**iOS: Keychain Services**
- Generic passwords: `kSecClassGenericPassword`, `kSecAttrService = "<bundle id>.twinui"`,
  `kSecAttrAccount = key`, `kSecValueData`, `kSecAttrAccessible` from `SecureAccess` (both
  `…ThisDeviceOnly`: never in a backup or moved to a new phone, as docs/opinions.md's "stays on the
  phone" wants).
- `SecItemAdd`, then `SecItemUpdate` on `errSecDuplicateItem`. `SecItemCopyMatching` with
  `kSecReturnData`; `errSecItemNotFound` → `None`; `errSecInteractionNotAllowed` → `Locked`.
  `SecItemDelete` (by service alone for `delete_all`).
- No entitlement: the app's default access group is enough. Sharing with an extension would need
  `keychain-access-groups` (G2), which is out of scope.
- **Keychain items survive uninstall on iOS.** To keep "gone with the app" true on both, `install`
  checks a `UserDefaults` flag (`twinui.secure.installed`; UserDefaults *are* removed with the
  app). If it's missing, it deletes this service's items, then sets it. Run that before anything
  can read. The cost is one read at launch.

**Android: Android Keystore + files**
- One AES-256-GCM key in the Android Keystore per `SecureAccess` (aliases `twinui.secure.v1` and
  `twinui.secure.v1.unlocked`): `KeyGenParameterSpec.Builder(alias, PURPOSE_ENCRYPT or
  PURPOSE_DECRYPT).setBlockModes(BLOCK_MODE_GCM).setEncryptionPaddings(ENCRYPTION_PADDING_NONE)
  .setKeySize(256)`, plus `setUnlockedDeviceRequired(true)` for `WhenUnlocked` (API 28+; on 26–27
  `WhenUnlocked` behaves as `AfterFirstUnlock`, which the doc says). Not StrongBox: it's much slower
  and absent on most phones.
- Each value is a file `noBackupFilesDir/twinui-secure/<hex SHA-256 of key>`: a version byte, the
  12-byte IV, the ciphertext with its tag. The key name is the GCM associated data, so a file
  renamed to another key fails to decrypt. Writes through `android.util.AtomicFile`.
  `noBackupFilesDir` is never backed up or transferred, whatever the app's `backup` setting.
- A decrypt that fails with `AEADBadTagException`, or a key that's gone (`KeyPermanentlyInvalidatedException`,
  a missing alias) → delete the file and answer `Lost`. `UserNotAuthenticatedException`, or a key
  that can't be used while locked → `Locked`.
- No dependency. **Not Jetpack Security's EncryptedSharedPreferences**: `androidx.security:security-crypto`
  was deprecated in 2025 (check its release notes when you build this). Tink
  (`com.google.crypto.tink`) is the maintained alternative if the hand-written GCM above isn't
  wanted. It's about 1 MB more.
- Removed on uninstall with the app's files. The Keystore keys go too.

## Permissions, manifest, entitlements, store review

None on either platform. On iOS, Keychain use counts as encryption that's exempt from export
documentation (it's the OS's), so `ITSAppUsesNonExemptEncryption` stays false. That's the app's own
answer to give; the reference page says so. Nothing leaves the phone, so no privacy-label entry.

## Threading and lifecycle

- Every call runs on the caller's thread in the adapter, with no thread hop: Keychain and Keystore
  calls are safe from any thread. The adapter serialises its own writes (one lock).
- The first `set` per access level creates the Keystore key, which can take tens of milliseconds.
  `install` creates both keys on a background thread at launch. A call that comes first waits on
  the same lock, so it's correct either way.
- Background work reads `AfterFirstUnlock` values while the phone is locked. `WhenUnlocked` values
  answer `Locked` there, and the docs give the example of a background sync needing its token as
  `AfterFirstUnlock`.
- Process death and restarts: nothing in memory to lose. An update of the app keeps everything.

## What differs between platforms, and how the API hides it

| | iOS | Android | API |
|---|---|---|---|
| Survives uninstall | yes, by default | no | wiped at the first launch after install (iOS), so both: no |
| `WhenUnlocked` before API 28 | — | not enforced | documented |
| Hardware | Secure Enclave protects the Keychain's keys | TEE (or software on old phones and emulators) | not exposed; `is_hardware_backed()` could come later |
| Restore to a new phone | `ThisDeviceOnly`: not restored | `noBackupFilesDir`: not restored | the same: gone |

## Test plan

- **Unit tests** (a `HashMap` fake): round trip; `get` of a missing key is `None`; bad keys
  rejected before the platform is called; `remove` and `clear`; `Lost` and `Locked` pass through;
  no platform → `Unavailable`. The reference page shows the 15-line fake an app's tests use.
- **Example screen**: key and value TextFields, Save, Load, Delete, and a status line
  (`id: secure-status`), plus a "time the read" line that shows the last `get`'s microseconds for
  the 5 ms criterion.
- **Maestro flow** `secure-storage.yaml`: save `token` = `abc`; `killApp`; launch; load → `abc`.
  Then delete → load shows nothing.
- **Uninstall**, by script around the flow (Maestro can't uninstall): save; `adb uninstall` and
  reinstall (Android) or `xcrun simctl uninstall` and install (iOS); load → nothing. This proves
  the iOS first-launch wipe.
- **Locked**, on the emulator: set a PIN (`adb shell locksettings set-pin 1234`), save a
  `WhenUnlocked` value, lock the screen (`adb shell input keyevent KEYCODE_POWER`), and read it
  from a background trigger (a notification action in the example, or `twinui-background` once
  it exists) → `Locked`. If that's too much plumbing for the first version, cover `Locked` in the
  unit tests and say so in the PR.
- **Real device**: none needed. The emulator's Keystore is software-backed, and the simulator's
  Keychain works.

## Acceptance criteria

- [ ] `set`/`get`/`remove`/`clear` round-trip on both platforms; values survive a process kill and
      an app update.
- [ ] Values are gone after uninstall and reinstall on both (iOS through the first-launch wipe).
- [ ] Android files live under `noBackupFilesDir` and are unreadable without the Keystore key
      (open one: it isn't the value).
- [ ] A value whose key is gone answers `Lost` once, then `None`.
- [ ] `WhenUnlocked` answers `Locked` while the phone is locked (API 28+, and iOS on a device with
      a passcode).
- [ ] A `get` takes under 5 ms on the emulator after warm-up (measured on the example screen), or
      the API changed to callbacks.
- [ ] No permission, entitlement or Info.plist key added.
- [ ] Unit tests, example, flow, reference page, CHANGELOG per the definition of done.

## Open questions

- Should secrets that need the user present (biometrics) live here, as `set_protected(key, value)`
  with a key that requires user authentication (Android `setUserAuthenticationRequired`, iOS
  `SecAccessControl` with `.userPresence`)? It's a natural follow-up once biometrics exists; leave
  it out of the first version.
