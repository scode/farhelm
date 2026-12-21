# Clicking "Saved microphone unavailable" in Settings triggers a save and retries the missing device

Reviewed commit: b274c26b8971613993359b0f3e0e96b9b28baa75

## TLDR

When a pinned microphone is disconnected and you open the Microphone picker in Settings -> Voice, clicking the "Saved
microphone unavailable" placeholder entry still writes a preference update to the helm and, if a recording is paused
waiting for a working microphone, tries to reopen the missing device.

## Details

Bucket: `other`. From the trailing review of
`a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Select::on_pick` fires on the synthetic `.retained(...)` unavailable placeholder

Reviewer record `voice-controls-and-settings/f2` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/settings/voice.rs:296`.

- Reviewed commit: `b274c26b8971613993359b0f3e0e96b9b28baa75`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

`crates/gui/farhelm-gui/src/settings/voice.rs:296-318` configures the Microphone `Select` with
`.retained("Saved microphone unavailable", HoverHelp::tooltip("Reconnect it or choose another microphone"))` and
`.on_pick(...)` (which sets `include_reselection = true` in `crates/gui/farhelm-gui/src/components/select.rs:262-269`).

In `crates/gui/farhelm-gui/src/components/select.rs:289-301`, `Select::entries()` constructs the retained option with
`SelectOption::new(chosen.clone(), label.clone(), help.clone())`, leaving `unavailable: None`. Previously, every
`.retained(...)` caller used `.on_choose(...)` (`include_reselection = false`), so selecting the retained entry was
always a no-op because `choices.chosen.as_ref() == Some(value)` (`components/select.rs:746`). With `on_pick`, `choose()`
bypasses that equality check and invokes the handler with the missing UID.

In `settings/voice.rs:306-318`, that handler unconditionally calls `save_choice` with
`voice_input_device_uid = Some(missing_uid)` (sending a redundant `PUT /api/preferences` write that can also hit a busy
refusal), and on `Outcome::Done` `crates/gui/farhelm-gui/src/settings.rs:1447` calls
`crate::voice::controller::switch(dialog.voice.device.value().clone(), cx)`. While a recording is paused after a failed
switch (`stream.is_none()`), `controller::switch` (`crates/gui/farhelm-gui/src/voice/controller.rs:519-534`) immediately
tries to open that unavailable UID again.

Note: fixing this must preserve reselection of a _present_ reconnected pinned device (which intentionally retries a
paused recording).

How to verify: With `voice_input_device_uid: Some("missing")` and `devices()` returning `Ok(vec![])`, open Settings ->
Voice, click `settings-voice-device`, and click `settings-voice-device-option-missing`: observe
`PUT /api/preferences {"voice_input_device_uid":"missing"}` sent to the helm.

Fix: Have `Select::choose` treat the synthetic retained entry as non-reselectable (skipping `on_pick` for the retained
placeholder while keeping it focusable as the initial focus target per `select.rs:195`), or check in `settings/voice.rs`
that a non-empty `uid` is present in the refreshed device list before saving and switching.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-controls-and-settings/f2` (finding), group `voice-controls-and-settings`, findings log line 4
