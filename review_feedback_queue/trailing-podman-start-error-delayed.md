# If Podman stops answering during automatic start, the start error waits indefinitely for another Stopped answer

Reviewed commit: 5713b1333b9fcc1eef9cc8df0b5700f47e6f565c

## TLDR

After an automatic start fails and subsequent checks get no answer, the user sees only a connection error. The actual
start failure and Resume option may never appear.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l6` at `crates/farhelm-helm/src/manager.rs:5442`.

Commit `5713b1333b9fcc1eef9cc8df0b5700f47e6f565c` (newly reachable for a disconnected place, earlier connected path
shares the issue)

crates/farhelm-helm/src/environment/lifecycle.rs:183-192 waits for parking before the provider command. manager.rs:5442
exits the only loop reading the result, parks at 4953-4960, then after release (lifecycle.rs:207) checks status again.
Failure at manager.rs:5336-5349 publishes only Unreachable. Lines 5444-5473 require another Stopped answer to retrieve
the start failure. The test at 18055-18076 waits for the failure to appear before simulating unanswered reads, missing
this ordering. Verify by tracing an unanswered check immediately after the hold. Collect the result independently of the
next Stopped observation, preserving the start error and remedy alongside later status uncertainty.

Suggested bucket: other, missed diagnostic and retry option during an outage.

Confidence: confirmed by source, no execution.

Possible cover: R-27AG8, R-JXX48, R-3RFY3 requires continued checks.

Proposed drop: none
