# Delete during a backlogged publication failure can drop the commit reply and strand the helm’s waiter

Reviewed commit: a86a766350eea83bf3cf61f20b9619a2eaf1061e

## TLDR

Likely, based on source inspection. A failed upload can hang on a connection that resumes normal traffic, or leave an
outstanding request behind after reporting failure.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l13` at `crates/farhelm-supervisor/src/service/uploads.rs:1313`.

Commit `a86a766350eea83bf3cf61f20b9619a2eaf1061e` (new two-message path, underlying cancellation issue predates it).

Source only. crates/farhelm-supervisor/src/service/uploads.rs:1294,1313-38 releases the lifecycle lock then queues two
replies. A Delete can signal while the priority queue is full. Lines 323-31,353-58 then drop the abort and try the Error
once, or drop only the Error if the abort filled the last slot. No retry follows (:392-410). A temporarily full queue
need not kill the connection. With neither reply crates/farhelm-helm/src/client.rs:4811-28 waits without a deadline.
With only the abort it returns but retire at :4880-83 removes only the upload, leaving the pending commit inserted at
:3120. Trace priority congestion followed by recovery with Delete after a failed publish. Hand off owed replies in order
outside the lifecycle wait or close the connection if delivery fails. Remove pending entries on abandoned requests.

Suggested bucket: other, rare failure during overlapping operations.

Confidence: likely, transient saturation and concurrent Delete required, no execution.

Possible cover: R-EDBS2, R-69QAJ.

Proposed drop: none.
