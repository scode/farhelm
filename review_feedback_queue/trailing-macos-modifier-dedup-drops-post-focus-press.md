# macOS native-key dedup drops first lone-modifier press after losing focus while held

Reviewed commit: b74e16ba816a28df04166954c220c2e47f163be5

## TLDR

On macOS, if Farhelm loses focus while a modifier key is held — for example when macOS opens the microphone permission
dialog during your first Right Option hold, or when you Cmd+Tab to another app and click back into Farhelm with a Left
Command voice shortcut — the next press of that same modifier key after returning to Farhelm is silently ignored. Voice
dictation does not start until you release the key and press it a second time (borderline `high`/`other`).

## Details

Bucket: `high` (borderline `high`/`other`, kept in `high` under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `high`: it breaks the
very first Right Option hold right after macOS's TCC microphone permission prompt steals focus, and affects every
Cmd+Tab-away-and-click-back for Left Command dictation shortcuts. What would move it down to `other`: releasing and
pressing the modifier a second time recovers immediately, and users on the default Right Option shortcut only hit it
when focus leaves while Right Option is held.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

NOTE: The vendored tree was replaced on 2026-12-23 (gpui-pre 0.3.12 to GPUI 0.3.0), and the bug came along unchanged.
The paths and line numbers in the finding below are those of the reviewed commit. In the tree that replaced it:

- `vendor/gpui-pre-macos/src/window.rs` is `vendor/gpui_platform_macos/src/window.rs`, and
  `vendor/patches/gpui/native-key/gpui-pre-macos-0.3.12.patch` is
  `vendor/patches/gpui/native-key/gpui_platform_macos-0.3.0.patch`.
- The check, still in `handle_view_event`, now calls `repeats_modifiers_change`. It drops an event only when both
  `previous_modifier_flags` and upstream's `previous_modifiers_changed_event` match it. After a release the window never
  saw, both do.
- Both fields start as `None`, and neither is cleared in `window_did_change_key_status`, the function the finding calls
  `handle_window_did_change_key_status`.

### `MacWindowState::previous_modifier_flags` is never cleared on key-window changes

Reviewer record `voice-prefs-and-capture/f1` (finding, log line 1); location:
`vendor/gpui-pre-macos/src/window.rs:3010`.

- Reviewed commit: `b74e16ba816a28df04166954c220c2e47f163be5`
- Suggested bucket: `high` (borderline `high`/`other`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `vendor/gpui-pre-macos/src/window.rs:3010-3018` (and `vendor/patches/gpui/native-key/gpui-pre-macos-0.3.12.patch`),
`handle_view_event` deduplicates `FlagsChanged` events by caching the raw AppKit `NSEventModifierFlags` in
`MacWindowState::previous_modifier_flags`:

```rust
PlatformInput::ModifiersChanged(_) => {
    let flags: NSEventModifierFlags = unsafe { msg_send![native_event, modifierFlags] };
    if lock.previous_modifier_flags.replace(flags) == Some(flags) {
        return;
    }
}
```

`previous_modifier_flags` is initialized to `None` at `vendor/gpui-pre-macos/src/window.rs:1163` and updated only at
line 3015; it is never cleared in `handle_window_did_change_key_status`
(`vendor/gpui-pre-macos/src/window.rs:3240-3320`) when the window resigns or becomes key.

Two concrete flows break:

1. **First-time Right Option dictation (`R-6VHWT`)**: the user holds Right Option in a focused agent terminal, caching
   `Alternate | RightAlternate`; `AVCaptureDevice.requestAccessForMediaType:` opens macOS's TCC permission dialog,
   stealing key focus (`windowDidResignKey:`); `voice_blur` (`crates/gui/farhelm-gui/src/actions.rs:871`) cancels the
   hold and resets `ModifierTracker`; the user releases Right Option while unfocused and clicks Allow; Farhelm becomes
   key with `previous_modifier_flags` still holding `Some(Alternate | RightAlternate)`; the next Right Option press
   matches `previous_modifier_flags` and is dropped.
2. **Left Command dictation shortcut (`R-AM5N4`)**: the user presses Left Command + Tab to switch away
   (`previous_modifier_flags` caches `Command | LeftCommand`), releases Command in the other app, clicks back into
   Farhelm, and presses Left Command to dictate; the press has identical `modifierFlags` and is dropped.

Upstream GPUI's replaced `previous_modifiers_changed_event` cache also did not clear on key-status change, but the
native-key patch introduces lone-modifier press detection that depends on seeing the first press after reactivation.

How to verify: On macOS, hold Right Option in Farhelm, click another window (or trigger the TCC microphone prompt),
release Right Option while unfocused, click back into Farhelm, and press Right Option — the first press is dropped and
dictation starts only on the second press.

Fix: Clear `previous_modifier_flags` in `window_did_change_key_status` (when the window resigns or becomes key), in both
`vendor/gpui_platform_macos/src/window.rs` and `vendor/patches/gpui/native-key/gpui_platform_macos-0.3.0.patch`.
Clearing that one field is enough, since the check needs both to match.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-prefs-and-capture/f1` (finding), group `voice-prefs-and-capture`, findings log line 1

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gpui-patches/f2`.

### Second review: where the stale state lives, and what is unverified

A whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` found the same defect independently, by reading.
It adds the following, with line numbers at that commit.

- The check is in `vendor/gpui_platform_macos/src/window.rs:3304-3317` (patch lines 125-135). It compares the logical
  modifiers, caps lock and the full AppKit flags. The saved logical value is also written in
  `window/native_views.rs:1215` and 1437. The resync in `become_first_responder` in that file returns early when the
  window has no native views, so it does not repair the state.
- After the swallowed press, the release differs and is delivered, but `ModifierTracker::changed`
  (`crates/gui/farhelm-gui/src/voice/mod.rs:248-285`) has no candidate by then and returns None, so nothing starts.
- Farhelm expects a fresh press here. When the window stops being active, `crates/gui/farhelm-gui/src/focus.rs:607-612`
  calls `voice_blur` with the comment 'A release can go to another application. Never carry a held dictation key across
  that gap.'
- Unverified premise: that AppKit sends the window no modifier event of its own on activation. This lowers the
  confidence from confirmed to likely until someone tries it on a Mac.
- Any other modifier event in Farhelm between the two presses clears the stale state. Two presses of different Option
  keys are also told apart by the flags.
- Test gap: `a_modifier_event_repeats_only_when_modifiers_and_appkit_flags_both_match` checks only the comparison, and
  Farhelm's voice tests inject events above this check, so neither can see the defect.
- Another possible fix is to resync both saved values from the current modifiers when the window becomes key.
