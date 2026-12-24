# A model typed without Enter is dropped silently when the user presses Launch or Restart

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user types a model name in the launcher and then clicks Launch without pressing Enter, the typed name is thrown
away and the session starts on the default or previous model, with no message. Restart with is meant to refuse in this
state, but the click gets past its check and the running agent is restarted on the old model. Tabbing to the button does
the same.

## Details

Bucket: `high`. An ordinary input sequence starts a session on the wrong model without a message, and in Restart with it
also stops a running agent. The conversation is kept, so nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-form-3/l3`, `gui-launcher-form-1/f4`, `gui-launcher-form-4/f5`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-BFTM7 says a custom id is applied with Enter; it does not say unentered text may be
dropped silently.

Location: `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:137`

Launcher::model_pending (model_field.rs:137-140) is 'error is set, or the list is opened and the field holds text'.
view.rs:1394 consults it only for Mode::RestartWith and says why (view.rs:1374-1376): 'restarting then would quietly
keep the session's old model while the field shows another'. New, Clone and Replace with have no check at all, even
while the line under the field says the typed model was not applied (an Enter that was refused leaves error set).

In Restart with the typed-text half does not survive a mouse click. The model list is a layer-manager popover, closed on
mouse DOWN outside it (layers.rs:2671 on_mouse_down_out). The next draw runs model_row, where FieldList::follow returns
true and close_model_list replaces the text with the current model and clears the layer (model_field.rs:281-286 and
262-267); the field's blur does the same (view.rs:915-920). The button acts on mouse UP, when model_pending is false if
a frame was drawn in between. Tab to the button blurs the field first, with the same result. launch_refusal then stops
the restart only if nothing else was edited ('Change a setting before restarting'); with another setting changed, such
as effort, the restart goes out with the old model.

The sibling field behaves the other way: folder_list_tests.rs:317
a_press_on_launch_uses_the_typed_folder_with_its_list_open sends mouse down on Launch, settles, asserts 'mouse-down
closed the list', then releases and asserts that the typed folder is launched. So the down-frame-up order is one the
project already tests as the real gesture, and typed text surviving a press on Launch is what the neighboring field
promises.

Test gap: view_tests.rs restart_with_model_enter_chooses_without_restarting (2908-2959) covers only the refused-Enter
route, where error persists. No test types a model and presses Launch or Restart without Enter, though
model_field.rs:136 and view.rs:1374 claim that case.

Verify: Restart with, change effort, type 'my-model', click Restart, and read the request's model.

Fix: keep the unapplied text as pending state across the close and refuse in every mode ('Press Enter to use the typed
model, or clear it'), or apply it on leaving the field.

Confidence: confirmed by source for New, Clone and Replace with, and for Restart by keyboard (Tab, then the button);
likely for a Restart click, the premise being that a frame is drawn between press and release, which an ordinary click
normally allows. Not executed.

Possible cover: R-BFTM7 (CONTRACT/launcher-composer.md) says Enter applies the model; it does not say the launch may go
ahead silently without it.

Keyboard route in detail: the blur listener (model_blur in view.rs, deferred with defer_in) calls model_blurred, then
close_model_list, so the list is closed and the field reset before the user can reach the button. It does not depend on
a redraw between press and release.

Mouse route: on mouse down, focus also leaves the field, to the button on Linux and to the dialog on macOS
(focus.rs:1797-1802), so the reset comes from both the blur and the next draw. If no frame is drawn between press and
release, Restart with still refuses.

leaving_the_model_field_closes_its_list (view_tests.rs:2508-2524) pins the discard on Tab. A registered custom agent's
model box is separate and applies each edit, so it is not affected.
