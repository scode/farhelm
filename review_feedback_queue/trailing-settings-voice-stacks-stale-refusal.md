# Voice shortcut and preamble stack a stale helm refusal under a new validation error

Reviewed commit: b274c26b8971613993359b0f3e0e96b9b28baa75

## TLDR

If saving a Voice shortcut or preamble fails at the helm and you then enter an invalid shortcut (such as a bare letter
or reserved chord) or invalid preamble, Settings shows both the new validation error and the old "Not saved" refusal
from the previous attempt stacked under the same control.

## Details

Bucket: `other`. From the trailing review of
`a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Draft::refusal()` stays rendered beneath `invalid` on local validation failures

Reviewer record `voice-controls-and-settings/f3` (finding, log line 7); location:
`crates/gui/farhelm-gui/src/settings/voice.rs:248`.

- Reviewed commit: `b274c26b8971613993359b0f3e0e96b9b28baa75`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/gui/farhelm-gui/src/settings/voice.rs:248-256` (`SettingsDialog::voice_page`), the shortcut column renders
both `controls.invalid` (`settings-voice-shortcut-invalid`) and `controls.shortcut.refusal()`
(`settings-voice-shortcut-error`) independently:

```rust
.children(
    controls.invalid.map(|reason| {
        choices::failure_line(format!("{SHORTCUT}-invalid"), reason, cx)
    }),
)
.children(controls.shortcut.refusal().map(|reason| {
    choices::failure_outcome(format!("{SHORTCUT}-error"), reason, cx)
}))
```

`Draft::refusal` is cleared only when `drafts::save` starts a new operation
(`crates/gui/farhelm-gui/src/drafts.rs:189`). When `rebind` (`settings/voice.rs:120-127`) or `bind_voice`
(`settings/voice.rs:155-160`) rejects a key locally (`physical_on` hit or `VoiceShortcut::parse` error), no save starts,
so `controls.shortcut.refusal()` from an earlier failed save remains `Some(...)` and renders directly below the new
local validation alert even though nothing was sent to the helm on this attempt.

`Preamble::render` (`crates/gui/farhelm-gui/src/settings/voice.rs:477-489`) has the same stacking when `self.invalid` is
set after an earlier failed helm save (`draft.refusal()` stays visible beneath `settings-voice-preamble-invalid`; note
`crates/gui/farhelm-gui/src/settings/file_types.rs:325-369` shares this preexisting pattern).

How to verify: In a GPUI test on Settings -> Voice, bind `f8` and reply `400` from the fake helm (displaying
`settings-voice-shortcut-error`), then click `settings-voice-shortcut` and press `a`. Both
`settings-voice-shortcut-invalid` and `settings-voice-shortcut-error` render simultaneously.

Fix: Suppress the older `draft.refusal()` line while a newer local `invalid` message is shown (for example, gate
`.children(controls.invalid.is_none().then(|| ...))`), or clear the draft refusal when a new validation failure
supersedes the prior save outcome.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-controls-and-settings/f3` (finding), group `voice-controls-and-settings`, findings log line 7
