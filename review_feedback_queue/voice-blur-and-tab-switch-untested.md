# No test fails if a held recording keeps going when the window loses focus or the tab changes

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. Two of the ways a dictation must end at once, switching to another app while holding
the key and switching to a shell tab, could break without any test noticing, leaving the microphone recording.

## Details

Bucket: `other`. A coverage gap over working code. A regression would leave the microphone recording, which is worth a
test.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-4/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/session_pane/tests.rs:3233`.

R-2P4J5 requires both ('Switching sessions or tabs ... cancel immediately. Losing window activation during a hold
cancels too'). Window activation: the only link is the observer in crates/gui/farhelm-gui/src/focus.rs:608-614, which
calls actions::voice_blur (actions.rs:939-944), which clears the key tracker and calls controller::blur. The tests that
claim the blur case, voice_cancellation_drops_pending_streams (crates/gui/farhelm-gui/src/session_pane/tests.rs:3233,
'Losing a key-up, switching away and losing the seat all end the receiver') and
voice_paused_audio_is_discarded_on_escape_blur_or_switch (4278), call controller::blur themselves, so they pass with the
observer or voice_blur removed. The three voice tests that really deactivate the window (2626, 2653, 2682) use a
hands-free recording and assert that it continues. Tab switch: AttachedTerminal::tab_hidden
(crates/gui/farhelm-gui/src/terminal/attached.rs:1743) reaches controller::cancel_target through leave_voice_target
(1805). a_tab_switch_disarms_pending_voice_uploads (crates/gui/farhelm-gui/src/terminal/set/tests.rs:1376) installs no
recorder and starts no recording; it covers only the voice_destination counter for an upload already handed over, so it
passes with the cancel_target call removed. By search, the only other tests that install a fake recorder are the Quit
test in crates/gui/farhelm-gui/src/bootstrap.rs and crates/gui/farhelm-gui/src/settings/voice_tests.rs, and neither is
about these two routes (settings/voice_tests.rs was judged from its search hits, not read).

Fix: in the voice module, start a hold with option(61, true), call deactivate_window, settle, and assert that the
stream's receiver is closed and recording_host is None, then that the late release does nothing; and open a session with
a shell tab, start a hands-free recording, click the tab, and assert the same.

Confidence: confirmed by source.

Possible cover: R-2P4J5's enforced_by list ends in 'review', which covers clauses without a test but not the claim in
the test's own doc comment.
