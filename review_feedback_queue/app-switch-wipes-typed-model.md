# Switching to another app and back wipes a half-typed model and reopens the model list

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Type part of a model name in the launcher, switch to another app and come back: the typed text is gone and the list is
open again. If a model was already picked with Enter, the field comes back blank, as though none were chosen. A message
saying why a typed model was not accepted disappears too.

## Details

Bucket: `other`. A few characters have to be typed again and a chosen model looks unset. The draft is right, and nothing
wrong launches.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-form-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:143`

The model field opens and closes on GPUI's on_focus and on_blur (view.rs:907-920). GPUI 0.3.0 raises those for window
activation as well as for focus moves: Window::draw compares window_active with the previous frame and builds a
WindowFocusEvent whose path is empty for the inactive side (gpui-0.3.0/src/window.rs:4301-4335), and an activation
change calls window.refresh() (window.rs:2519-2536), so that frame is drawn. On deactivation model_blurred closes the
list and replaces the typed text with the chosen model (model_field.rs:153-156, 262-267). On return model_focused clears
the error and the highlight, sets the text to '' and opens the list (143-150), with no check that focus moved within the
window. After a pick the field keeps focus (view_tests.rs the_model_list_filters_and_enter_picks_the_highlighted_row
asserts it), so the blank field on return follows an ordinary completed choice. R-P7CB7 (CONTRACT/keyboard-focus.md:257)
says switching apps is not by itself moving on; that rule is written about pending results, so it supports this by
analogy only. In Restart with it also clears the error that makes Restart refuse (model_pending).

The folder field has the same listeners (view.rs:882-895), but its text is the draft's, so there only its dropdown
reopens.

Test gap: no launcher test deactivates the window with a field focused; the only deactivate_window in the launcher tests
is launch_tests.rs:920, for the pill.

Fix: ignore focus and blur events caused by activation (check window.is_window_active() in the blur, and remember that
the blur was an activation change on return), as focus.rs:611 already separates the two.

Confidence: confirmed by source; not observed in a running app.

Possible cover: none.
