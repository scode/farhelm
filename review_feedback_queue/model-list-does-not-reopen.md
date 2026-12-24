# After a pick, clicking the model field or pressing Down does not reopen its list

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Click the model field, choose a model, then change your mind and click the field again: nothing opens. Down and Up do
nothing either. To see the models again the user has to edit the text in the box, which filters by what is already
there, or leave the field and come back.

## Details

Bucket: `other`. A visible annoyance with workarounds. Nothing wrong is launched.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-form-3/f8`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:143`

The list is opened from two places only: model_focused (model_field.rs:143-149), run by the field's focus event
(view.rs:911-915), and model_typed (158-165). A pick closes the list and leaves focus in the field: OptionRow takes no
focus and marks its press handled (components/option_row.rs:202-206), a press on a floating popover leaves focus alone
(layers.rs:71-72), and view_tests.rs:2432-2435 asserts the focus for an Enter pick. A later click on the focused field
raises no focus event, and the field's own press handler only calls prevent_default when the editor is already focused
(components/text_input.rs:1536-1543). model_arrow (168-182) acts only while the list is open. Enter in the closed field
does nothing.

The folder field differs on the keyboard: folder_arrow opens a closed list (folder_list.rs:203-217). It shares the dead
click, since folder_focused is also run only by the focus event (view.rs:886-890); Down is the way out there.

Typing in the same state is a separate problem: the new characters are added to the text already shown. That can be
fixed without making a click or an arrow open the list.

Verify: from the_model_list_filters_and_enter_picks_the_highlighted_row, after the pick click launcher-model, then press
Down, and check for launcher-model-list.

Fix: open the list, and empty the field as a fresh focus does, on a press in the focused field with a closed list, and
on Up or Down with a closed list.

Confidence: confirmed by source; not executed.

Possible cover: a test comment at view_tests.rs:2489 ('typing, not a click, opens the list again, as in the old
combobox') shows the click half was known and carried over; it says nothing about the arrows. For the folder field only,
CONTRACT/launcher-flow.md R-NE0C2 says 'typing reopens it' and is silent on a click. No rule found for the model list.
