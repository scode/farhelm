# The restart test dropped its check for a stale stop label on the first natural-exit listing

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A regression showing a restarted agent as stopped by the user until the next background pass would now pass this test.

## Details

### Source from `maintenance/l2`

Change under review: fef83318a8d06d44f21c5b66f19fff5e7bfee1ca

Location: `crates/farhelm/tests/e2e/restart_under_concurrency.rs:556`

The earlier check used the listing returned by wait_for_exit_code. At crates/farhelm/tests/e2e/harness.rs:1845-1853 that
helper checks only status and code. Lines 556-570 of restart_under_concurrency.rs discard its result and check only
after reconciliation. The branches are distinct at crates/farhelm-supervisor/src/service/status.rs:398-411. A dead
terminal with recorded Running uses line 404, while after the exit is committed the annotation comes from 400-403. A
wrong annotation in the former branch escapes both new assertions. Retain the returned listing and assert its annotation
too. This is a test coverage regression only.

Suggested bucket: other, maintainer tooling only. Confidence: confirmed by source inspection, no runtime observation.

Possible cover: none

Proposed drop: none
