# Filtering the model list and pressing Enter stores the typed fragment as a model, not the listed match

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In the launcher's Model field a user types part of a name, such as "mini" or "gpt-6-l", sees the list narrow to the
model they want, and presses Enter. Farhelm does not choose that model. It stores the typed fragment as a custom model
ID, shows it like any chosen model and says nothing. The session then starts with a model name that does not exist.

Pressing Down first does not help as expected: the first Down lands on "Harness default", which stays at the top of the
list whatever is typed, so Down and Enter choose the agent's default model.

## Details

Bucket: `high`. Filtering a list and pressing Enter is how most pickers work, and it ends in a session on a wrong or
invalid model without an explanation. The field does show the fragment before Launch, which is the argument for `other`;
two of three reviewers' reports suggested `other`.

`model_enter_target` (`crates/gui/farhelm-gui/src/launcher/model.rs:170-234`) uses a row only if the user moved to it
with the arrows. Otherwise text that is not a full catalog ID or an exact family word becomes `ModelEnterTarget::Custom`
(lines 220-223), although `model_options` (94-127) matched rows by substring. `model_enter`
(`launcher/view/model_field.rs:185-237`) then calls `choose_custom_model` (`launcher/draft.rs:915-931`), whose only
notice is about a cleared effort. `model_highlight` (`model_field.rs:121-134`) highlights a row for an exact family word
only, so "sonnet" picks the listed model while "sonn" is stored as typed.

For the arrow half: `model_options` always starts with `HarnessDefault` (`model.rs:105`), and `step(None, Down, count)`
returns row 0 (`launcher/view/field_list.rs:54-68`). The test
`the_model_list_filters_and_enter_picks_the_highlighted_row` (`launcher/view_tests.rs`, about 2420) types "mini" and
needs "down down enter".

The field's only instruction is hover help: "Type to filter models, use a short family name, or enter a custom model
ID." It does not say that a filtered row needs an arrow key or a click.

Verify: with Codex chosen, type a fragment that matches one model, press Enter and read the draft's model.

Fix: while the text filters the list, make the first matching model the highlighted row, and offer an explicit row such
as 'Use "gpt-6-l" as a custom model ID' for the other meaning. At the least, say under the field that a custom ID the
list does not contain was applied.

Interaction with planned work: `plans/queue/launch-answers-tell-the-truth.md` makes leaving the field resolve the text
as Enter does, and says so itself: "an unfinished filter left in the field becomes a custom model id, as Enter already
makes it." Once that lands, Tab and a click on Launch reach the same result, so this becomes easier to hit. That is a
planner's note in a plan, not an accepted gap in a rule.

Possible cover: R-BFTM7 (a custom ID is applied with Enter), R-CE2QH, R-PZTP9 ("Prefixes and full IDs keep their usual
model-text behavior") and R-95K17 ("so a half-typed filter never becomes a custom ID") describe the mechanism. None
discusses text that matches listed rows or accepts the result. `model-typing-joins-harness-default-label.md` is a
different way to store a wrong ID.

Confidence: confirmed from source for what is stored and chosen. How each agent reports an unknown model was not
checked.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
