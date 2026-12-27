# Deleting sessions during read retries retains their retry entries for the supervisor’s lifetime

Reviewed commit: 215a8dba69556e5e9441bed40562cb07ae9284eb

## TLDR

Long-running supervisors retain a small amount of memory for every session deleted with a failed read still waiting. The
one-minute timeout never cleans up those entries.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `resume-1/l26` at `crates/farhelm-supervisor/src/service/report_files.rs:248-255,294-300`.

In crates/farhelm-supervisor/src/service/, report_files.rs:294-300 allocates by session ID. Its only removal at :248-255
requires a report to settle. Delete removes the files at teardown.rs:1188-1196, so :222-230 no longer visits that ID and
even orphan cleanup at :471-483 only removes files. The clock at :132-135 is consulted only on another read. Caller
confirmation: handlers.rs:1434-1438 only requires the pending-report guard at core.rs:15061-15062 for bulk Replace.
Ordinary Delete proceeds to teardown without settling the unreadable report. Check by following deletion between
attempts of core/tests/report_retry.rs:410-427. Retire entries on deletion with synchronization against an in-flight
drain, or prune retired IDs during reconciliation. The earlier warning set already had this limitation for store errors,
but unreadable transcripts and pin failures previously settled immediately and now allocate permanent state on this
path.

Suggested bucket: other, small per-session memory leak with no observed user work loss.

Confidence: confirmed by source, no runtime measurement.

Possible cover: none

Proposed drop: none
