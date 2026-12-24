# The model field's refusal stays, and Restart stays blocked, after the user fixes it elsewhere

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Type a Claude model while Codex is chosen and press Enter: the launcher says to switch to Claude. After switching, the
line still says so. In Restart with, the same leftover blocks the restart: after picking a valid model through search, a
template or Reset choices, Restart still says to choose a model, although the field shows one.

## Details

Bucket: `other`. A false message and a wrong refusal that focusing the field clears. Nothing is lost or launched
wrongly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-form-3/l10`, `gui-launcher-form-2/f6`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: Partly touched by trailing-model-enter-empty-leaves-stale-row-error.md: a note there says
Reset choices never clears the field's error and that Restart with then stays blocked. That item's own defect is a
second Enter in an empty field. The agent choice, search and template routes are new.

Location: `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:73`,
`crates/gui/farhelm-gui/src/launcher/view/model_field.rs:138`

ModelField::error is set by model_enter (model_field.rs:199-235) and cleared only in model_field.rs: on focus, on
typing, by a completed pick there, and by Escape with the field focused. A search for model_field across the launcher
finds no other code touching it. The routes that change the agent or model from outside the field all end in chose or
changed without clearing it: the agent buttons (view/choices.rs:121-133), search's Agent and Model rows (view/search.rs,
apply_search_row, Row::Harness, Row::Model and Row::HistoryModel), Reset choices (view.rs:1752-1769) and a template
batch (view.rs, apply_now). changed (view.rs:1109-1124) clears the launch refusal, notes and questions 'so the user is
never told about a draft they already changed', but not this line. sync_fields does update the closed field to the new
model, so the line contradicts what is above it.

Restart with: refusal() (view.rs:1393-1398) refuses while model_pending, and model_pending is true whenever error is set
(model_field.rs:137-140). The agent type is held there, so the route is a search pick of a model that agent offers, a
template that sets a model, or Reset choices. Restart is then refused until the user focuses the Model field, which
clears the error.

Keeping the line when focus leaves is intended: the field's doc and the_model_error_lasts_until_a_pick_or_escape
(view_tests.rs:3480 on) say it stays so the user can go and choose the agent it names. The defect is that choosing that
agent, or a model by another route, does not end it. That test only tabs away; no test chooses the agent or a model
elsewhere while the line shows.

Verify: extend that test by clicking the Claude button while the line shows. For Restart with, in
restart_with_model_enter_chooses_without_restarting, pick gpt-5 through search after the refused 'sonnet', then press
Restart.

Fix: clear the error wherever an edit changes the draft's agent type or model, Reset included.

Confidence: confirmed by source; not executed.

Possible cover: the field's own doc says 'cleared by the next completed choice', which a search pick or an agent choice
arguably is. CONTRACT/launch-agent-options.md R-0WA5C gives the message's words, not how long it stays. The Restart
refusal's intent is view.rs:1373-1376, a typed model not yet applied.

The places that clear the error are all in model_field.rs: focusing the field (144), typing (159), a choice in the field
or its list (220, 250, 263) and Escape in the field (307). Workaround today: click into the model field and leave it. In
New and Clone nothing is refused, but the stale line stays.

`trailing-model-enter-empty-leaves-stale-row-error.md` reports another way this error gets stuck (a second Enter in an
empty field) and mentions the Reset choices route in a note. Clearing the error on every completed choice does not cover
that item's empty-field case.
