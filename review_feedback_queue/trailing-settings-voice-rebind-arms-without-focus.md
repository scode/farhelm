# Voice shortcut rebind arms key capture even when focus_in_layer refuses focus

Reviewed commit: b274c26b8971613993359b0f3e0e96b9b28baa75

## TLDR

On macOS, if an agent approval card floating over Settings holds focus and you click Change shortcut in Settings ->
Voice, the button enters rebinding mode without receiving focus. Pressing a lone modifier such as Right Option does
nothing, dead keys handled by the input method are missed, and clicking into another field such as the Voice preamble
does not cancel rebinding, so subsequent keystrokes keep getting captured as shortcut attempts.

## Details

Bucket: `other`. Rare precondition (an agent approval card holds focus over Settings -> Voice on macOS when clicking
Change shortcut); Escape or clicking the button again recovers, and key capture swallows keys rather than authorizing an
approval, so there is no security or data-loss impact.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `SettingsDialog::rebind` does not check whether `shortcut_focus` gained focus

Reviewer record `voice-controls-and-settings/f4` (finding, log line 9); location:
`crates/gui/farhelm-gui/src/settings/voice.rs:146`.

- Reviewed commit: `b274c26b8971613993359b0f3e0e96b9b28baa75`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

`SettingsDialog::rebind` (`crates/gui/farhelm-gui/src/settings/voice.rs:111-162`) arms the app-wide key capture slot
(`actions::arm_key_capture`), sets `self.voice.capture = Some(ModifierTracker::default())`, and calls
`focus::focus_in_layer(&self.voice.shortcut_focus, &Mark::take(cx), window, cx)` (`settings/voice.rs:146-154`) without
checking whether focus actually moved to `shortcut_focus`.

On macOS, pressing a `Button` (`OnPress::Control`) does not move focus
(`crates/gui/farhelm-gui/src/focus.rs:1711-1715`). While Settings is open, focus may sit in an agent approval card
(`R-EN4P4`, `focus.rs:111-114`, `layers.rs:3321` — for instance after clicking a `ScrollBox` or `FactLine` stop in
`approvals/card.rs:503,647`, which uses `OnPress::Focus`). When the user clicks `settings-voice-shortcut` in that state:

1. `focus::in_layer` (`crates/gui/farhelm-gui/src/focus.rs:820-840`) sees `!layer.contains_focused(window, cx)` because
   the approval region sits outside Settings' layer container, and returns `InLayer::Refuse`. `focus_in_layer` silently
   does nothing (`focus.rs:698`).
2. `self.voice.capture` remains `Some(...)` and `actions::arm_key_capture` remains armed globally.
3. GPUI dispatches `ModifiersChangedEvent` (`vendor/gpui-pre/src/window.rs:6813-6827`) and `ImeConsumedKeyEvent`
   (`vendor/gpui-pre/src/window.rs:6777-6809`) only along the focused `dispatch_path`. Because `shortcut_focus` is not
   on that path, neither `.on_modifiers_changed(...)` nor `.capture_ime_consumed_key(...)` on the shortcut column
   (`settings/voice.rs:226-244`) receives events: lone-modifier rebinding (`R-AM5N4`) fails silently and IME-consumed
   dead keys are missed.
4. Because `shortcut_focus` never gained focus, `cx.on_blur(&shortcut_focus, ...)` (`settings/voice.rs:51-56`, checked
   via `previous_focus_path.last() == Some(&focus_id)` in `vendor/gpui-pre/src/app/context.rs:579-580`) never fires when
   the user later clicks into `settings-voice-preamble` or another focusable control. `actions::arm_key_capture` stays
   armed and intercepts keydowns across the window until Escape, another chord, or clicking `Change shortcut` again.

How to verify: In a GPUI test on macOS (`click_focuses_controls == false`), open Settings -> Voice with a waiting agent
approval card containing a `ScrollBox` above it, focus the card's scroll box, and click `settings-voice-shortcut`.
Observe that `settings-voice-shortcut` renders `"Press a shortcut or Escape to cancel"` while
`shortcut_focus.is_focused(window)` is `false`, releasing Right Option does not save a shortcut, and focusing
`settings-voice-preamble` does not disarm capture.

Fix: Ensure `shortcut_focus` actually receives focus before keeping capture armed (either move focus via a
focus-coordinator helper that allows focusing a control the user clicked in the topmost layer even when an approval card
held focus, or check `self.voice.shortcut_focus.is_focused(window)` after the focus move and disarm/refuse rebinding if
focus did not move), and/or observe modifier and IME-consumed-key events on the root capture path while key capture is
armed.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-controls-and-settings/f4` (finding), group `voice-controls-and-settings`, findings log line 9
