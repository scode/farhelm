# A second child lookup failure skips the scope kill and marker sweep during rollback

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

A failed launch can leave avoidable survivors even when the scope manager is available.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l11` at `crates/farhelm-supervisor/src/service/sweep.rs:1513`.

In crates/farhelm-supervisor/src/service/core.rs:17072–17095 an unreadable pin intentionally keeps both cleanup
attempts. A successful first read instead hands a root to service/sweep.rs:1511–1514, where a transient error on the
immediate second read (1647–1659,1692–1696) returns before either cleanup mechanism. #6090 starts passing these roots.
This matters especially at core.rs:13001–13018 when no session remains to retry. The error reports an unreadable process
but no scope attempt. Preserve the error while excluding that root and attempting the independent scope and marker
cleanup, as on first-read failure.

Suggested bucket: other, a reported cleanup failure leaves work for manual recovery

Confidence: confirmed early return in source, impact depends on second read failing

Possible cover: R-A2RY0 requires visible failure, which occurs. R-XJFA6 may cover survivors from coincident faults.

Proposed drop: none
