# Parking test cannot distinguish saving the replayed shell position from keeping the departure copy

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A bug that revives an obsolete shell position when a background replay finishes could pass the new test.

## Details

Review report scrollback-1/f1 on 5d759ad673cd71d24b0c97b2c14d7298b5cd7253

Extending the citation through the actual assertion. crates/gui/farhelm-gui/src/terminal/set/tests.rs:10770-10812 uses
replay_history with the same history on departure, while parked and after reopening. The helper at 1605-1635 uses the
same origin and 200 rows. session_pane.rs:772 already saves the departure place via leave_session, so deleting the
settlement handoff at session_pane.rs:485 still supplies the expected line. The liveness assertions prove replay, not an
updated save. Make the parked replay move the saved row onto the live screen, then let it reenter history under the same
generation before reopening. Require continued following to distinguish the two mechanisms.

Suggested bucket: other, this is a regression coverage gap.

Confidence: confirmed by source inspection only

Possible cover: none

Proposed drop: none
