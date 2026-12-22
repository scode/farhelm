# Modified Escape during lone-modifier voice hold with focus layer open is not consumed

Reviewed commit: 6439ad0b35ad25ed15259b28c862ebcc1dd036ad

## TLDR

If you hold a lone modifier (such as Right Option) to dictate, open the microphone picker menu (or have another
focus-taking layer open), and press Escape to cancel, Farhelm cancels the recording but fails to consume the modified
Escape key and its repeats—and does not close the menu either, leaking the keystroke to whatever is focused.

## Details

Bucket: `other` (key-consumption and focus-layer correctness gap on a specific voice-hold + open-menu interaction; no
security or data-loss impact).

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `voice_cancellation` lets modified Escape fall through without matching `Dismiss`

Reviewer record `voice-claude-and-docs-tooling/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/actions.rs:789-792`.

- Reviewed commit: `6439ad0b35ad25ed15259b28c862ebcc1dd036ad`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Reachable in shipped UI by clicking the microphone picker chip (`voice-input`) on the recording pill while
  holding the lone modifier (the exact scenario `voice_menu_escape_disqualifies_a_hold` intends to test).

In `crates/gui/farhelm-gui/src/actions.rs:789-792` (`voice_cancellation`), after `keys.modifiers.key_down()` and
`discard_lone_press(cx)` have already cancelled the active hold:

```rust
let escape = down.keystroke.key == "escape";
if escape && crate::layers::focus_layer_open(window, cx) {
    return false;
}
```

While holding a lone modifier (Option, Command, Control, or Shift), pressing Escape on macOS delivers a modified
keystroke (`alt-escape`, `cmd-escape`, `ctrl-escape`, or `shift-escape`), not plain `escape`. `Dismiss` is bound
strictly to plain `"escape"` (`crates/gui/farhelm-gui/src/actions.rs:513`), and GPUI's `Keystroke::should_match`
(`vendor/gpui-pre/src/platform/keystroke.rs:108`) requires exact modifier equality when `key_char` is `None`. Letting
`alt-escape` fall through therefore does not dismiss the open focus-taking layer. Because `voice_cancellation` returned
`false` before pushing `down` onto `VoiceKeys::held` and before stopping propagation, neither the cancelling press nor
its held repeats are consumed, violating `CONTRACT/voice-dictation.md` `R-6VHWT`.

`voice_menu_escape_disqualifies_a_hold` (`crates/gui/farhelm-gui/src/session_pane/tests.rs:3310-3342`) masked this by
simulating plain `keys(fleet.cx, "escape")` at line 3330 while Right Option (`option(61, true)`) was still held, rather
than `press(fleet.cx, "alt-escape", false)`.

How to verify: Change `keys(fleet.cx, "escape")` in `voice_menu_escape_disqualifies_a_hold` to
`press(fleet.cx, "alt-escape", false)` and observe that `focus_layer_open` stays `true` while `voice_cancellation`
returns `false` and does not consume `alt-escape` or its repeats.

Fix: Restrict the `focus_layer_open` fallthrough to unmodified Escape (`!down.keystroke.modifiers.modified()`)—matching
`voice_key_down` at `actions.rs:810`—and consume modified Escape (pushing it onto `VoiceKeys::held` and returning
`true`, without arming `note_voice_escape`'s `fresh_presses` while `focus_layer_open` is true so a subsequent plain
Escape still closes the menu), or explicitly handle modified Escape in layer dismissal if Option+Escape is meant to
close the menu.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-claude-and-docs-tooling/f1` (finding), group `voice-claude-and-docs-tooling`, findings log line 1
