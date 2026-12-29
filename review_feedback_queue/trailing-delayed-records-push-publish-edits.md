# A delayed records push can publish edits made after its first snapshot

Reviewed commit: 898326a6fe487101fd8163479bc446f3a873c01b

## TLDR

A retry can include newer unfinished edits in the earlier push, even if that push already arrived.

## Details

Review agent-4/l2 at 898326a6fe487101fd8163479bc446f3a873c01b

Revising the earlier dismissal because .agents/agent-records.md:89-93 explicitly promises “Edits that arrive while it
runs stay local for the next push.” A single writer can edit while awaiting a push. Trace
xtask/src/records/clone.rs:744-775,810-818. A stalled push exits before saving the unconfirmed commit, or exhausts quick
retries. xtask/src/records/retry.rs:115-135 re-enters mod.rs:159-162,222-259 after 5–15 minutes. The fresh push starts
with no unconfirmed IDs and snapshots the current named directories. Even when sync recognizes its own landed push and
preserves newer edits, the new snapshot includes them. Carry the original commit IDs and frozen path contents across the
wait or refuse on a changed snapshot. This extends the existing quick-retry resnapshot issue across an unlocked wait.
Static analysis only. Additional confirmation: xtask/src/records/clone.rs:32-38 promises the same change on a newer
base. xtask/tests/records.rs:1293-1328 explicitly describes concurrent log edits as normal and checks that late edits
stay local, but only on a successful first push.

Suggested bucket: other, maintainer tooling. Confidence: confirmed by source.

Possible coverage: none
