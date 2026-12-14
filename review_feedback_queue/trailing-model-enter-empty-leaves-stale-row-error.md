# Pressing Enter on an empty model field after #5504's stale-row refusal closes the list while leaving STALE_ROW stuck under the field

Reviewed commit: 3be82e15f4368754b1c41a879c2b414405e178f1

## TLDR

When a highlighted model row leaves the open model list while the input is empty (for example after an agent-switching
template shortcut), the first Enter rightly refuses as stale and shows 'That choice is no longer available; choose a
current result'. If the user then presses Enter again to dismiss the empty list, the list closes and the field returns
to 'Harness default' (or the chosen model), but the stale-choice error stays stuck under the closed field until the user
refocuses the model field.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Pressing Enter on an empty model field after #5504's stale-row refusal closes the list while leaving STALE_ROW stuck under the field

Reviewer record `retired-cursor-and-experimental-labels/f3` (finding, log line 19); location:
`crates/gui/farhelm-gui/src/launcher/view/model_field.rs:216`.

Reviewed commit: 3be82e15f4368754b1c41a879c2b414405e178f1 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When a highlighted model row leaves the open model list while the input is empty (for
example after an agent-switching template shortcut), the first Enter rightly refuses as stale and shows 'That choice is
no longer available; choose a current result'. If the user then presses Enter again to dismiss the empty list, the list
closes and the field returns to 'Harness default' (or the chosen model), but the stale-choice error stays stuck under
the closed field until the user refocuses the model field. Details: In
crates/gui/farhelm-gui/src/launcher/view/model_field.rs:202-207 (added in 3be82e15f4368754b1c41a879c2b414405e178f1),
when self.model_field.highlighted is Some and explicit_model_index(&rows) is None, model_enter clears
self.model_field.highlighted, sets self.model_field.error = Some(super::search::STALE_ROW.to_owned()), and returns with
the list still open. Unlike every prior model_field.error (NeedsHarness, NeedsHarnessForFamily, OwnedElsewhere),
STALE_ROW can be set when model_input is empty or whitespace-only (the exact setup tested in
crates/gui/farhelm-gui/src/launcher/view_tests.rs:3287, enter_on_a_highlighted_model_that_left_the_list_says_so). On a
subsequent Enter with empty/whitespace input, model_enter_target (crates/gui/farhelm-gui/src/launcher/model.rs:188-189)
returns ModelEnterTarget::Nothing, and model_field.rs:216 calls self.close_model_list(window, cx) without clearing
self.model_field.error. Because close_model_list (model_field.rs:282-287) calls FieldList::close (field_list.rs:154-161,
which takes self.layer), the layer-dismissal follow path in model_row (model_field.rs:305-309) does not run either.
Result: the list closes and displays model_display(&self.draft), while launcher-model-error remains rendered below it
until the user clicks back into the field. (Note: similarly, clicking Reset choices in launcher/view.rs:1709-1726 never
clears self.model_field.error either, though reset_choices predates this range; in Restart with, any leftover
model_field.error keeps model_pending() true at view.rs:1345 and blocks Restart with 'Choose a model before restarting'
even after Reset choices.) Fix: clear self.model_field.error = None in the ModelEnterTarget::Nothing arm at
model_field.rs:216 (and, separately if desired, in Launcher::reset_choices). Verify by extending
enter_on_a_highlighted_model_that_left_the_list_says_so with a second keys(cx, "enter") and asserting !has_node(cx,
"launcher-model-list") and !has_node(cx, "launcher-model-error").

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `retired-cursor-and-experimental-labels/f3` (finding), group `retired-cursor-and-experimental-labels`, findings log
  line 19
