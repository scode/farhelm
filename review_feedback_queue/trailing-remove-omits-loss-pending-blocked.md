# Remove omits the loss of pending blocked-session marks

Reviewed commit: 0331e49779cc71db656c1a4e06fb9e436354848d

## TLDR

Removing and re-adding a host brings back its sessions without the indication that an agent was waiting for help.
Neither removal question mentions that loss.

## Details

Review hosts-7/l4 at 0331e49779cc71db656c1a4e06fb9e436354848d

Source inspection. crates/gui/farhelm-gui/src/hosts/remove.rs:126–137 lists pins, groups, mutes and read marks, shared
with approvals/model.rs:1466. crates/farhelm-helm/src/store.rs:3218 deletes the row and
store/session_blocked.rs:1–10,45–50 defines a separate cascading mark. It is independent of read state and absent from
the supervisor cache. Verify by following the foreign key and the separate read and blocked writers. Mention blocked
indicators alongside read marks in the question and help and pin the distinction in the wording test.

Suggested bucket: other, a missed status indication. No session or work is deleted. Confidence: confirmed by source.

Possible coverage: R-KFV1D and R-KAMR0 describe the mark.

Synthesis clarification: this is an omission in the new explanation, not a newly introduced loss or a claim that marks
survive. R-JM5AR in CONTRACT/hosts-connection.md expressly defines notification marks as read and cleared marks. R-M52H9
in crates/farhelm-helm/src/session_list/INTERNALS.md separates blocked marks, and CONTRACT/session-status-row.md:613–635
(R-ZXCRA, R-3N5WK) establishes the visible consequence. A still-running session reported blocked only via agent notify
can leave the Waiting filter on re-add. R-H5QRN requires matching wording on the card, which the shared constant
achieves. Neither that rule nor the host-removal contract expressly requires an exhaustive list. The proposed text
should mention agent-reported Waiting, not imply every detected question disappears.
