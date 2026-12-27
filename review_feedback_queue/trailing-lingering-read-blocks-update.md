# A stalled optional lingering read after a refusal can abort Update before the supervisor restarts

Reviewed commit: 6351938646979d46facc6b5f575032304c4b9505

## TLDR

Even if the host promptly refuses to enable lingering, a slow check of the existing setting can now fail the update,
leaving the old supervisor running with new files installed.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-2/l17` at `crates/farhelm-helm/src/provisioning/backend.rs:4297`.

In crates/farhelm-helm/src/provisioning/backend.rs:4294-4309 the new show-user runs synchronously before the original
failure status can return. Trace an immediate privilege refusal followed by a read still waiting at 60 seconds. The two
typical 25-second bus waits noted there are not enforced upper bounds on host command execution.
capture_child_with_status at :2537-2564 times out, and :1315-1322,3589-3596 propagate the error before
linger_failure_outcome. service.rs:4090-4094 aborts before plan.rs:864-870 restarts and attaches. Previously the refusal
ended the script immediately. R-23V6X and R-0WK6P require continuing on a privilege refusal. Preserve the tagged refusal
separately and time-bound the optional verification independently, keeping the warning if verification cannot finish.
provisioning.rs:14778-14803 supplies only immediate reads.

Suggested bucket: other, partial update requiring retry in an unusually slow optional check

Confidence: confirmed source path conditional on a read that stalls beyond the outer deadline, no execution

Possible cover: R-2TYD7 requires failing a command with missing status, hence separate the check from the command whose
result matters. R-2N1JJ accepts delay but does not explicitly accept aborting Update. Distinct from systemd-3/l2 which
concerns the container launch budget.

Proposed drop: none
