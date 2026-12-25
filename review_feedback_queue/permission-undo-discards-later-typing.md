# Undo on the red permission banner also discards everything typed since the agent switch

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Switching to an agent that has no guarded mode shows a red banner, "Permissions changed", with Undo, for about eight
seconds. If the user has already gone on to type the initial prompt, a session name or a folder and then presses Undo to
get the old agent back, all of that typing disappears too. The button's help says "Revert to your settings from before
switching agents", which does not suggest it. There is no redo.

## Details

Bucket: `other`. The queue's rules treat unsaved form input as something the user can recreate, though a long prompt is
not quick to retype.

`Escalation::undo` holds the whole draft from before the switch (`crates/gui/farhelm-gui/src/launcher/draft.rs:352-353`,
filled at 1111). `undo_escalation` (`launcher/view/escalation.rs:173-186`) assigns it over the current draft, "whatever
was edited since", and `sync_fields` writes the old values into every field. The banner deliberately stays up while the
user edits elsewhere, and hovering or focusing it pauses the countdown, so edits in between are normal.

The test `an_escalating_switch_shows_the_banner_and_undo_restores_the_draft` (`launcher/escalation_tests.rs`) pins that
a name typed after the switch is lost, so it changes with the fix.

Fix: let Undo restore only what the agent switch changed (agent, model, effort, permission, flags, wrapper prefix,
conversation and tab) and keep the prompt, name, host and folder edited since. If the full restore is wanted, say so in
the button's help.

Possible cover: R-2456G (`CONTRACT/launch-agent-options.md`) says "Undo restores the draft before the switch", and
R-WZ9QD (`launcher/INTERNALS.md`) says that "permission Undo restores" the prompt. Both describe the behavior; neither
gives a reason or accepts the loss, so a fix changes their wording. The maintainer's decision recorded in
`TRIAGE_OUTCOMES.md` for `typed-model-dropped-by-launch-press.md`, that Farhelm should not take away what the user typed
last, points the same way. `permission-undo-leaves-folder-list-filtered.md` concerns the same button but another effect.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
