# A template picked while the model list loads is applied over choices the user makes afterwards

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user picks a template, sees no effect because the model list is still loading, and then picks something else, such
as a recent setup or Guarded by hand. When the list arrives, the earlier template is applied on top and changes the
newer choice. A template that sets YOLO then turns YOLO back on.

## Details

Bucket: `high`. It can turn a deliberate Guarded choice back into YOLO without a user action. The form shows the result,
so harm needs the user to miss it; if triage counts that, this is highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-2/f5`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-TZDNA and R-P2NN2 say a press waits for the catalog; neither mentions edits made in
between. R-Y78T9's 'presses apply in order' speaks of template presses only.

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:1172`

apply_batch queues the template while the catalog is out (view.rs:1172-1176). read_catalog's reply runs every queued
batch against the draft as it then stands (view.rs:509-528). waiting_batches is emptied only by that reply, by a sent
launch (view.rs:1743), at view.rs:3477 and by opening Save as template (view/save.rs:86). Hand edits, take_recent
(view/recents.rs:93-133) and Reset choices do not touch it, so edits end up in a different order from the user's
actions. The mark kept with each batch decides only where focus goes (view.rs:1240-1247).

Route: in New, Clone, Replace with or Restart with, press Down and Enter on a template that sets YOLO, then choose
Guarded before the catalog answers. The template then puts YOLO back. A recent setup clicked after the template is
likewise partly overwritten, and the form's source line then names the template. The wait can last as long as another
ordered command: the catalog read uses the ordered lane, which starts a command only after the preceding one replies
(R-17MA0), and plain Replace, Restart and host updates use it too.

Why wrong: R-DSP39 has a template act as hand edits do, and the later explicit choice loses. The form does show the
result, but the change arrives without a user action.

Verify: a_press_waits_for_the_open_launchers_catalog (templates/dispatch_tests.rs:1390) checks only that the batch
applies. No test with an edit in between was found. Not run.

Fix: drop or re-confirm a waiting batch when the user edits a field it sets, or block edits visibly while it waits.
Holding Launch while a template waits would not fix this.

Confidence: confirmed from source, not observed running.

Possible cover: R-TZDNA and R-P2NN2 say a press waits for the catalog. Neither passage mentions edits made in between.
