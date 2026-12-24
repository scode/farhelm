# The test that a recovery preference is refused after the user moved on passes without that check

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an action in a dialog removes the control in use, Farhelm may send keyboard focus to a place the action named, but
must not do so once the user has pressed a key or clicked since. The one test of that refusal at the moment focus is
recovered would still pass if the refusal were deleted, so a regression that yanks focus after the user moved on would
go unnoticed.

## Details

Bucket: `other`. A test gap only. The product check is present and correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-4/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/focus_tests.rs:3327`

a_recovery_preference_is_refused_once_the_user_moved_on (focus_tests.rs:3322-3352) states the preference, dispatches 'x'
inside one cx.update, and only after that update sets near_shown to false and redraws. The key press makes the window
dirty: Window::dispatch_event refreshes when the input modality changes to keyboard
(vendor/gpui/src/window.rs:6828-6837), dispatch_key_event draws a dirty window before handling the key
(window.rs:7249-7252), and the coordinator's note_input refreshes when its own keyboard flag flips (focus.rs:2129-2150).
No key was pressed earlier in the test, so both flags flip. In GpuiMode::Test, flush_effects also draws every dirty
window as the update returns (vendor/gpui/src/app.rs:2495-2509). These frames still draw the near control, so
arm_preferred (focus.rs, 'While a frame is prepared') arms the preference and its deferred end drops it, exactly as in
a_recovery_preference_speaks_only_for_the_next_frame. When the near control is then hidden there is no preference left,
and recovery picks the start control whatever preferred_target's has_moved_on test says. Deleting
`has_moved_on(&preferred.chosen, cx) ||` from preferred_target would leave the test green. The sibling test's NOTE
(focus_tests.rs:3387-3389) names this trap; this test's own comment ('no frame is drawn between the ask and the press')
covers only half of it. Other tests do not fill the gap: settings/credential_tests.rs
a_closing_save_that_missed_hosts_leaves_focus_to_recovery_once_the_user_moved_on and its question variant click before
the preference is asked for, so they exercise the early return in recover_in_layer_to; templates/dispatch_tests.rs
a_shortcut_removing_the_focused_control_moves_focus_to_the_search has no input in between. The focus CONTRACT lists this
test under enforced_by for R-RW94D. How to verify: remove the has_moved_on condition from preferred_target and run this
one test; by source reading it passes (not run here). Fix: hide the near control inside the same update, and use an
input that counts but does not draw a frame that still shows it first (for example set near_shown to false before
dispatching a mouse press in that update; a key press would draw, and so answer the preference, before it is counted),
then assert focus on start. Product code: the check itself is present and correct, so no user harm exists today.
Reviewer's bucket suggestion: other (test gap only). Confidence: confirmed from source; not executed. Possible cover:
none known.
