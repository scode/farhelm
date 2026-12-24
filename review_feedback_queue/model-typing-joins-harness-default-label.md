# Typing in the model field after Escape or a pick adds to the words 'Harness default'

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Click the model field, press Escape or pick 'Harness default' with Enter, then type a model name. The name is added to
the words already in the box, so the list finds nothing useful, and Enter makes 'Harness defaultopus' the chosen model.
The launch is then refused with a message about whitespace. Clicking the box again does not empty it.

## Details

Bucket: `other`. The joined text is visible, and in the 'Harness default' case the helm refuses the launch. Nothing
wrong runs unless the user accepts a joined id they can see.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-form-3/l6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Two test comments show the behavior was known; no rule states it.

Location: `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:262`

close_model_list (model_field.rs:262-267) writes model_display(draft) into the input, and model_display returns the
label 'Harness default' when no model is chosen (81-86). Escape closes the list through FieldList::follow in model_row
(300-309) and an Enter pick closes it through pick_model; focus stays in the field in both cases (view_tests.rs:2433
asserts it for a pick). Kit's set_value puts a single-line caret at the end (gpui-base-1.1.0
src/input/base/state.rs:1452-1474 and 1563-1575) and selects nothing. The next character raises Changed, and model_typed
(159-166) reopens the list on the combined text without emptying it; only model_focused empties the field, and a click
in a field that already has focus raises no focus event. model_enter_target (launcher/model.rs:170-234) with an agent
type chosen falls through to ModelEnterTarget::Custom with the text as is, and choose_custom_model (draft.rs:901-913)
stores it unchecked. The helm refuses it at launch: validate_model_id (crates/farhelm-helm/src/launches.rs:1590-1610)
rejects whitespace.

With a model already chosen the same thing extends that id ('gpt-5' then 'opus' gives 'gpt-5opus'), which has no
whitespace, so the helm's literal check does not refuse it and it can be launched as a custom id. That case is weaker:
the box shows a real id, and editing it may be what the user wants.

Tests: view_tests.rs the_model_error_lasts_until_a_pick_or_escape says after its Escape 'The field shows the chosen
model again, and typing would add to it, so it is focused afresh, which empties it', and tabs out and back to avoid it.
escape_closes_the_model_list_first (2480 on) types 'x y z' after a pick, 'as in the old combobox', and asserts only that
the list opens. So the joining was known to whoever wrote the first test, but neither test states it as wanted for the
'Harness default' label, and no rule does.

A related untrue comment: model_display's doc says the field 'empties itself when focused for typing, so the escaped
spelling never becomes a typed model'. For a stored model holding a hidden character, typing after a pick or Escape does
start from the escaped spelling.

Verify: from the test above, start with no model, press Escape, type 'opus', read model_text.

Fix: when typing reopens a closed list, treat the display text as a placeholder (empty the field, or select it all, when
the list closes with focus kept).

Confidence: confirmed by source; not executed.

Possible cover: the two test comments quoted above; no rule found.
