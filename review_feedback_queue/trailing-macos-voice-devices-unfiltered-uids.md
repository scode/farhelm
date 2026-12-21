# CoreAudio devices() does not filter invalid, empty, or duplicate UIDs

Reviewed commit: b74e16ba816a28df04166954c220c2e47f163be5

## TLDR

If a macOS audio driver (such as a virtual microphone or buggy AudioServerPlugIn) reports an empty device UID, a UID
that fails Farhelm's saved-preference limits (over 512 bytes or containing control characters), or two devices with the
same UID, Farhelm still lists it in the microphone pickers. Choosing an empty-UID device in Settings silently saves
System Default instead, duplicate UIDs collide on menu item IDs and focus handles, and an out-of-grammar UID always
fails with a validation error when picked.

## Details

Bucket: `other`. From the trailing review of
`a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `mac::devices()` passes unfiltered CoreAudio UIDs to picker consumers

Reviewer record `voice-prefs-and-capture/f2` (finding, log line 8); location: `crates/farhelm-desktop/src/voice.rs:415`.

- Reviewed commit: `b74e16ba816a28df04166954c220c2e47f163be5`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/farhelm-desktop/src/voice.rs:415-427`, `mac::devices()` queries every CoreAudio device with input channels
and pushes `InputDevice { uid, name }` unconditionally:

```rust
fn devices() -> Result<Vec<InputDevice>, String> {
    let mut inputs = Vec::new();
    for id in property(SYSTEM, b"dev#", b"glob")? {
        if has_input(id).unwrap_or(false)
            && let (Ok(uid), Ok(name)) = (text(id, b"uid "), text(id, b"lnam"))
        {
            inputs.push(InputDevice { uid, name });
        }
    }
    Ok(inputs)
}
```

Downstream callers rely on `devices()` returning unique, valid `VoiceInputDeviceUid` strings:

1. `crates/gui/farhelm-gui/src/settings/voice.rs:256-298` uses `""` as the sentinel option value for "System Default"
   (`// Empty is outside the UID grammar, so it unambiguously means System Default`) and converts `value.is_empty()` to
   `None` (`voice_input_device_uid: null`) on pick. If `devices()` returns an entry with `uid == ""`, `SelectList`
   (`crates/gui/farhelm-gui/src/components/select.rs:628-634, 688-693`) inserts two options sharing value `""`,
   producing colliding `MenuItem` IDs (`"{id}-option-"`) and a shared `FocusHandle`, and picking that device silently
   clears the pin to System Default.
2. Duplicate UIDs across two `AudioDeviceID`s produce duplicate `MenuItem` IDs and shared `FocusHandle`s in `SelectList`
   (`select.rs:688-693`) and duplicate `MenuItem` IDs (`"voice-device-{uid}"`) in
   `crates/gui/farhelm-gui/src/voice/overlay.rs:437-441`.
3. A UID longer than 512 bytes or containing control characters passes `devices()` and appears selectable, then is
   unconditionally rejected with HTTP 400 by `VoiceInputDeviceUid::parse` (`crates/farhelm-proto/src/voice.rs:128`) in
   `put_preferences` (`crates/farhelm-helm/src/preferences.rs:155`).

How to verify: Inspect `crates/farhelm-desktop/src/voice.rs:415-427` alongside `crates/farhelm-proto/src/voice.rs:128`
(`VoiceInputDeviceUid::parse`), `crates/gui/farhelm-gui/src/settings/voice.rs:256-298`,
`crates/gui/farhelm-gui/src/components/select.rs:628-634, 688-693`, and
`crates/gui/farhelm-gui/src/voice/overlay.rs:437-441`.

Fix: In `crates/farhelm-desktop/src/voice.rs::mac::devices()`, skip any device whose `uid` fails
`farhelm_proto::voice::VoiceInputDeviceUid::parse(&uid)` (which already rejects empty, >512-byte, and control-character
UIDs) or has already been seen in a `HashSet<String>` (leaving `resolve(None)` untouched so macOS System Default can
still capture even from a device with an unpinable UID).

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-prefs-and-capture/f2` (finding), group `voice-prefs-and-capture`, findings log line 8
