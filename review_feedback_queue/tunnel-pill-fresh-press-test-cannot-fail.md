# The test that closing the tunnel list keeps a fresh key press passes without the protection

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test claims to protect a deliberate second key press on the tunnel button from being ignored, but it would pass even
with the protection removed. No user-visible fault exists today.

## Details

Bucket: `other`. Test quality only. No fault that a user can see.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/layers_tests.rs:2898`

an_ordinary_close_from_the_pill_keeps_a_fresh_press (layers_tests.rs:2898-2941) says that if the ordinary close were
noted as the closing press, 'the same key pressed again within the repeat interval ... would be swallowed'. It presses
x, closes the list, moves focus and presses a fresh x, asserting that it counts as the user moving on. note_closing
(focus.rs:283-298) sets fresh_presses only when the recorded keystroke is Escape ('fresh_presses && keystroke.key ==
"escape"'), and Closing::repeated_by (focus.rs:260-267) swallows a non-held key only when fresh_presses is set. So with
the guarded condition removed (layers.rs close_taking's 'why == CloseCause::Dismissed &&' in focus_was_inside, about
layers.rs:1722), return_to would note x with fresh_presses false, the fresh x would still count, and focus would stay on
the pill (ReturnTo::Control with the pill focused): no assertion changes. The other assertions are premises. Same
reasoning for the real keys the pill's toggle takes (Enter, Space): a fresh one is never swallowed, so the reason given
at layers.rs:1716-1719 ('must not swallow a quick second press that reopens it') no longer holds as written either; what
noting the close would still change is that held repeats of the toggling key are swallowed. Verify: read the two
functions, or drop the Dismissed condition and run this test. Fix: test what still differs (a held repeat after the
ordinary close, or an Escape-recorded press followed by an ordinary close and a fresh Escape), or delete the test and
correct the comment.

Reviewer's bucket suggestion: other (test quality, no user-visible fault). Confidence: confirmed by source; the mutation
was not run. Possible cover: none.
