# The cancellation test can miss late data because independent readers enqueue out of order

Reviewed commit: 1ae68abc72b7ceb3dcb8c9582fd07b29d2235cd2

## TLDR

A broken cancellation can pass the new test if the second download runs first.

## Details

Review hosts-1/l1 at 1ae68abc72b7ceb3dcb8c9582fd07b29d2235cd2

crates/farhelm/tests/e2e/file_downloads.rs:125-162 grants credit then stops checking after the second window.
crates/farhelm-supervisor/src/service/downloads.rs:233-267 spawns a separate producer per read. Lines 288-309 await disk
and credit before enqueue. Even if abort were ignored, the first producer could still be awaiting its next read when the
second window is enqueued. R-99B7G orders queued frames only. Check producer termination via a test seam before draining
through the second window.

Suggested bucket: other, test coverage only. Confidence: confirmed by source, no runtime observation.

Possible coverage: none
