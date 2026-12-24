# Holding Escape to cancel a drag also clears every mark once the key repeats

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user drags a session while some sessions are marked and holds Escape a little too long to cancel, the drag is
cancelled and then all the marks disappear as well.

## Details

Bucket: `other`. Marks are quick to redo.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-REG31 covers a held Escape after closing a dialog or menu or cancelling dictation, not
after a drag.

Location: `crates/gui/farhelm-gui/src/session_list/pin_drag.rs:994`

`catch_escape` (`pin_drag.rs:994-1000`) cancels the drag and stops that one Dismiss without arming the closing guard.
Held repeats then run Dismiss again: the interceptor (`actions.rs`, intercept) stops a held key only when `note_press`
reports it swallowed or its action is in `ONCE_PER_PRESS`. `note_press` (`focus.rs`) returns false for a held key with
no closing guard set, and `ONCE_PER_PRESS` does not list Dismiss. With no drag on, `catch_escape` passes the key on, and
the list column's own Dismiss handler (`session_list.rs`, id session-list) calls `escape_in_list`, which clears all
marks (`marking.rs`). Focus is on the grip, inside that column, as
`escape_a_lost_release_and_a_release_outside_send_nothing` asserts after Escape. The Shift sweep handles this case:
`catch_sweep_escape` calls `focus::note_closing`(true, ..), and
`an_interrupted_sweep_restores_marks_and_rejects_the_late_release` sends a held Escape. That outer handler acts only on
sweeps. `the_escape_that_ends_a_drag_goes_no_further` tests a single press and then a deliberate second Escape, so it
cannot see this. It contradicts the module's own rule that Escape 'ends it and goes no further'.

Verify: mark a row, drag a grip, press Escape, then dispatch a KeyDownEvent for escape with `is_held` true; the marks
should remain.

Fix: call `focus::note_closing`(true, window, cx) in `catch_escape` when it cancelled a drag.

Reviewer's suggested bucket: other. Marks are quick to redo.

Confidence: confirmed by source; not observed in execution.

Possible cover: none known. R-REG31 covers a held Escape after closing a dialog or menu or cancelling dictation, not
after a drag.
