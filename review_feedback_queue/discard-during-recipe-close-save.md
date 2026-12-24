# Discarding a recipe while a closing Save is storing it does not stop the save and hides a refusal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With several unsaved forms you answer Save to the close question, press Back in the recipe editor while an earlier form
is saving, and answer Discard just after the recipe's own save went out. The recipe is stored anyway. If the helm
refuses it, Settings stays open on the recipe list with no reason shown.

## Details

Bucket: `other`. It needs two presses inside helm round trips that are normally milliseconds, and the user had just
approved that save.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-2/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The 'Races a person would have to win inside a sub-second window' filter is close, but the
recipe the user discarded is stored durably and a refusal is shown nowhere, so its recoverability condition is not
clearly met.

Location: `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:196`.

The editor outlives `close_editor` until the save's completion runs: `dispatch_edit`
(crates/gui/farhelm-gui/src/settings/editing.rs) moves a strong handle to it into the loop's continuation. So the save
loop does go on, and Settings can still be closed.

loaded() orders file types, preamble, ntfy and checkouts before the recipe, so the leave question can open while the
recipe is only queued. advance_loop does not look for an open question, so the save starts under it, which the
crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs module docs say cannot happen ('the question is never
asked over a save already out'). Discard calls depart without a busy() check, unlike leave(). close_editor clears the
section's editor (crates/gui/farhelm-gui/src/settings/recipes.rs:616). On a refusal the completion writes the reason to
the detached editor, its update succeeds, so `shown` is true and the operation store's copy is forgotten too
(crates/gui/farhelm-gui/src/settings/recipes/editor.rs, save()); edit_finished then stops the loop and shows Recipes,
now the plain list.

Verify with the fake helm: drafts in File types and a recipe, Close, Save, hold the first reply, Recipes, Back, reply,
Discard, then refuse the recipe PUT.

Fix: have Discard do nothing, or say why, while busy().

Confidence: confirmed by source, timing not observed.
