# With Skip on, single Replace can send before the screen reflects that a message no longer needs recovery

Reviewed commit: 1c09beda5c7eedbb01c6675a2bd1525471982762

## TLDR

With Skip enabled, a press can replace immediately even though the session still showed an at-risk message when the user
clicked.

## Details

Review composer-6/l2 at 1c09beda5c7eedbb01c6675a2bd1525471982762

Confirmed the live check survives. crates/gui/farhelm-gui/src/session_pane/header.rs:839-874 and
crates/gui/farhelm-gui/src/session_pane/card.rs:698-703,838-846 pass shown row and Skip, but
crates/gui/farhelm-gui/src/session_list/replace.rs:382-387 recomputes loss at activation. Compare
crates/gui/farhelm-gui/src/drafts.rs:1035-1060,1101-1104: settling a message can independently remove the last reason to
ask. R-DT3YT and R-CR7XB require the shown state for skipped actions. Capture the loss flag alongside the row for all
single entry points, refusing a mismatch until redrawn. Check a settlement before redraw under Skip. Synthesis confirms
the same issue for the row menu. crates/gui/farhelm-gui/src/session_list/menu.rs:769-797 freezes the row and Skip but no
loss flag, and crates/gui/farhelm-gui/src/session_list/replace.rs:299-315 passes these to begin. A prompt echo at
crates/gui/farhelm-gui/src/direct_agent/view.rs:3869-3894 changes outbox loss independently of the list row
(crates/gui/farhelm-gui/src/direct_agent/outbox.rs:793-798). The recovery example uses the expanded end-of-range loss
predicate. The live decision itself dates to #6955.

Suggested bucket: other. Confidence: confirmed by source for the snapshot mismatch. New losses still force a question,
so no established loss of draft text from this mismatch.

Possible coverage: none
