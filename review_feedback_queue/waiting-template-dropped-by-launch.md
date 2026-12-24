# A template picked while the model list loads is dropped silently when the user launches

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Open Clone or Replace with, pick a template and press Enter to launch. If the model list has not loaded yet, the box
empties as if the template had been applied, but the session starts with the old settings and the template is forgotten,
without a word. If the template would have turned Guarded on, the session starts in the source's YOLO mode.

## Details

Bucket: `high`. A session launches, or replaces its source, without a template the user explicitly picked, and nothing
says so. A lost Guarded choice can start a YOLO session, which could be read as highest; the form still shows the
settings that launch, and a host that asks before YOLO still asks.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-search-2/f3`, `gui-launcher-search-1/f1`. Source and contract
analysis only, unless the text says otherwise.

Coverage check when recorded: R-TZDNA (templates/INTERNALS.md) specifies the drop: a waiting batch 'is applied when the
read answers, or is dropped if a press of Launch sends the draft first'. It gives no reason, does not call the loss
accepted, and does not say the user is left without a sign. R-B589R does the same for Save as template. R-5NHH8 covers
only a sub-second wait.

Location: `crates/gui/farhelm-gui/src/launcher/view/search/start.rs:147`,
`crates/gui/farhelm-gui/src/launcher/view/search.rs:459`

take_start_row hands a template to take_search_row (start.rs:146-149), which empties the box, closes the list and calls
apply_batch (view/search.rs:441-469, 598). With the catalog neither read nor failed, apply_batch only queues the batch
(view.rs:1172-1176). No code found shows a waiting template. Launcher::refusal does not look at the queue
(view.rs:1377-1417), and submit clears it once the request is sent (view.rs:1741-1743). template_revision, which
withdraws an older Replace with or Restart with consent, rises only when a batch applies (view.rs:1216).

Length of the wait: the catalog read goes in the ordered lane (launcher.rs:134-153; operations.rs read, Lane::Ordered).
R-17MA0 starts an ordered command only after the preceding one replies, and plain Replace, Restart and host updates are
ordered as well (operations.rs:264-295). So the wait can last as long as an unrelated command, not just one local read.

Route: Clone and Replace with open complete, with focus in the command field, so Down, Enter, Enter reaches this. The
tl: search and template shortcuts use the same queue.

Why wrong: an explicit choice is discarded with no message at the pick or at the launch.

Verify: launch_drops_the_batches_waiting_for_the_catalog (templates/dispatch_tests.rs:1568-1601) pins the drop with a
shortcut in New and a click on Launch. It asserts nothing about telling the user, and does not cover Replace with. Not
run.

Fix: refuse Launch with a reason while a batch waits, or show the waiting template and hold the press. That alone does
not stop a waiting template from overwriting edits the user makes in the meantime, which is a separate defect.

Confidence: confirmed from source, not observed running.

Possible cover: R-TZDNA, R-NBMCM (crates/gui/farhelm-gui/src/templates/INTERNALS.md); R-5NHH8 for a sub-second wait
only.

Holding Launch would need R-TZDNA changed. What is left to decide is the silence and whether Launch should wait; the
code follows R-TZDNA.

begin_host_wake clears the queue too (view.rs:3477). view_tests.rs:2314 pins that Launch works while the catalog is out.
With nothing else running, the wait should be very short; its length behind a slow ordered command is inferred from
R-17MA0, not measured.

Second route: Save as template pressed while a template waits builds its candidate from the draft without that template
and then clears the queue (view/save.rs:86). The saved template lacks the edits, again without a word. R-B589R specifies
this drop ('presses still waiting for the catalog read are dropped', enforced by dispatch_tests.rs:2505) and also says
nothing about telling the user.

Other rules that bear on it: R-DSP39 says applying a template makes its edits as hand edits would, R-0GZCQ asks that a
failed operation surfaces, and R-Y78T9 says 'presses apply in order'. R-QWG1W makes a taken `tl:` row one of these
batches.

One reviewer suggested `other`, because the drop follows a written rule, the window is normally short and the form shows
the settings that launch. A drop of the finding on R-TZDNA was considered and not proposed: the rule's text neither
accepts the loss nor gives a reason.
