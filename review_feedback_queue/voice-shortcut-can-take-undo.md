# Dictation can be bound to Cmd+Z, which then no longer undoes in the agent prompt editor

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Settings is supposed to refuse a dictation shortcut that collides with one of the app's fixed shortcuts. It refuses
Copy, Paste and Select All but accepts Undo and Redo. With Cmd+Z chosen (or imported in a configuration bundle),
pressing it in a directly integrated agent's prompt starts or stops the microphone instead of undoing the edit.

## Details

Bucket: `other`. The user has to pick the chord, and the Edit menu item still works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-direct-grid-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: None accepts it. R-TQJ0F lets an explicit Control chord take precedence over a terminal
control sequence, which arguably covers Ctrl+Z and Ctrl+Y but not Command chords. (CONTRACT/voice-dictation.md R-AM5N4,
R-6VHWT; crates/farhelm-proto/src/gui_api/CONTRACT.md R-TQJ0F)

Location: `crates/farhelm-proto/src/voice.rs:15`.

`RESERVED_VOICE_SHORTCUTS` (`crates/farhelm-proto/src/voice.rs:15-35`) has cmd-a, cmd-c, cmd-v, cmd-x, cmd-q, cmd-h and
cmd-m but not cmd-z or cmd-shift-z, nor Linux's ctrl-z and ctrl-y. `VoiceShortcut::parse` accepts any modifier plus a
letter that is not in the list (`voice.rs:44-99`), so cmd-z passes in Settings, at the helm
(`crates/farhelm-helm/src/preferences.rs`, `put_preferences`) and on import
(`crates/farhelm-helm/src/store/config_bundle.rs:2630-2634`). Undo and Redo are items of the Mac app's Edit menu
(`crates/gui/farhelm-gui/src/desktop/menu.rs:59-60`; `crates/gui/farhelm-gui/src/components/text_input.rs:966-1007`).
The text field toolkit binds cmd-z and cmd-shift-z on macOS, ctrl-z and ctrl-y elsewhere (gpui-base 1.1.0,
`src/input/base/state.rs:331, 333, 351, 353`). `voice_key_down` matches the saved chord and consumes the key
(`crates/gui/farhelm-gui/src/actions.rs:799-845`). Two tests claim this coverage and cannot catch it:
`shortcuts_preserve_typing_and_fixed_bindings` (`voice.rs:186`) checks only that each entry of the list is refused, and
`voice_reservations_cover_fixed_shortcuts_on_both_platforms` (`crates/gui/farhelm-gui/src/actions_tests.rs:47-96`)
builds its expected set from the terminal key table, the physical keys, the control-key editing rows and a hand-written
list, none of which includes Undo and Redo. Spec: R-AM5N4 says to reject collisions with fixed Farhelm shortcuts;
R-TQJ0F says fixed shortcuts on either platform are reserved.

Verify: `VoiceShortcut::parse`("cmd-z") returns Ok by reading.

Fix: reserve both platforms' Undo and Redo chords and add them to the GUI test's expected set.

Confidence: confirmed by source, not executed.

Possible cover: none that accepts it. R-6VHWT's 'This takes precedence over ordinary Farhelm shortcuts and editing' is
about the key press that cancels an active hold (its detail: 'When that key cancels an active hold, consume the
cancelling press'), not about which chord may be saved. R-TQJ0F accepts that an explicit Option or Control chord can
take precedence over typing or a terminal control sequence; that does not cover Command chords, though Ctrl+Z and Ctrl+Y
arguably fall under it. Neither rule defines 'fixed shortcut', so a maintainer could read it as excluding the text
field's own keys; Cut, Copy and Select All are reserved, which argues against that reading. The caret-movement chords
(cmd-left, alt-left and similar) are also unreserved, but the grammar's own refusal text offers arrow keys with
modifiers, so they are not part of this finding.
