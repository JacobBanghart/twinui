# twinui-sms

Send a text from Rust without the messages app: `SmsManager`'s multipart send, with sent and
delivered status. The app needn't be the default SMS app: Android writes what it sends into the
messages provider, so it shows in the person's messages app. Android only (iOS doesn't let apps
send texts: `Failed { error: Unavailable }`; twinui-links' `compose_text` is the composer both
have).

## API

```rust
pub enum SmsPermission { Granted, Denied, Undetermined }
pub enum SmsError { Denied, Unavailable, NoService, RadioOff, Invalid, NotDelivered, Failed { message: String } }
pub enum SmsUpdate { Sent { parts: u32 }, Delivered, Failed { error: SmsError } }
pub fn permission() -> SmsPermission;
pub fn request_permission(answer: impl FnOnce(SmsPermission) + Send + 'static);
pub fn send(to: &str, body: &str, updates: impl FnMut(SmsUpdate) + Send + 'static);  // never prompts
pub fn number(text: &str) -> String;   // "+1 (555) 123-4567" → "+15551234567"
```

`Sent` once every part has gone; `Delivered` if the network reports delivery for every part (not
every carrier does); `Failed` instead, once.

## Permissions and store

`SEND_SMS` (dangerous). Play allows it only for an app whose core use is texting or that is the
default SMS/assistant handler (SMS and Call Log policy). `android.hardware.telephony` is
optional.

## Testing

On the emulator, a text to its own number (+1 555 123 4567 on current images) comes back to it:
examples/voice/flows/sms.yaml shows Sent then Delivered, and the provider has the sent copy
(type 2) and the received one (type 1).
