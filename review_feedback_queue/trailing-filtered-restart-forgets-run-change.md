# Filtering a queued Restart can erase an already observed failed-run change and let Restart stop the newer run

Reviewed commit: 4270f75cf0b99193a0d559a0186ac66bf901386e

## TLDR

Likely, based on source inspection. A marked Restart waiting behind another session can stop a newer failed agent if its
row leaves the list before its turn, even when the app already saw the change.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/l1` at `crates/gui/farhelm-gui/src/session_list/bulk.rs:557`.

crates/gui/farhelm-gui/src/session_list/bulk.rs:327-329,547-564,1439-1464 checks only the current row. A new run
(another session can request restart via crates/farhelm/src/agent/CONTRACT.md:365-367) can fail while the batch is
waiting. Once confirmed the queue does not retain observed changes (:1608-1619 only reconciles an open question).
Filtering away the nonselected row makes is_some_and false. Compare bulk_start_tests.rs:1413-1450 with :1485-1501, which
covers a hidden Replace only. restart.rs:494-502 sends no run. crates/farhelm-helm/src/sessions.rs:3556-3567 forwards
bulk, crates/farhelm-supervisor/src/service/core.rs:13705 and crates/farhelm-proto/src/lib.rs:1084-1092,1559-1561 still
admit a resumable Error. service/core/direct_agents.rs:1076-1086,3914-3923 can close that still-running failed agent, as
core.rs:4110 only checks Running. Preserve observed invalidation on queued rows independently of subsequent filters, and
carry expected run through bulk Restart for unseen changes. Additional source confirmation of the live Error premise:
crates/farhelm-supervisor/src/direct_agent/runtime.rs:2683-2699,2738-2747 reports Error even while connected without
exit, as runtime/tests.rs:2666 illustrates. service/core/direct_agents.rs:899-908 returns Ok(true) for a live process.
Timing of the second failure remains conditional.

Suggested bucket: highest, can stop a newer process outside the listed run.

Confidence: likely by source, assumes a resumable direct agent fails again with its process still alive before the
queued turn. No execution.

Possible cover: R-7VQSH keeps hidden work queued, R-ZHVGQ allows nonworking restart, but neither addresses a known newer
failed run under R-4B1FS and R-T6SEX. Earlier queue had no run check, new confirmed batches inherit the gap.

Proposed drop: none
