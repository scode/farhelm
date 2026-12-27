# Upload outcome test can hang instead of diagnosing an early route failure

Reviewed commit: a86a766350eea83bf3cf61f20b9619a2eaf1061e

## TLDR

A regression that refuses an upload before contacting the supervisor can hang the new test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l10` at `crates/farhelm-helm/src/uploads.rs:1931`.

Revised location to point directly at the join. Source only. crates/farhelm-helm/src/uploads.rs:1850-1934 joins a timed
request with an untimed cut future waiting for lost. The peer holds lose while waiting for BeginUpload. If the router
returns early, the harness stays alive until the join finishes and the peer's read has no deadline
(crates/farhelm-helm/src/rest_harness.rs:1792-1803). The five-second timeout cannot finish the join. Trace a refusal
before BeginUpload. Bound the entire exchange including peer completion, identifying the ending under test.

Suggested bucket: other, test diagnosis.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.
