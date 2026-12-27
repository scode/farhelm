# A second failed process read can skip both cleanup mechanisms for a deleted session’s replacement

Reviewed commit: 299c194624fb6c2d9cd06334861c0801333b2b10

## TLDR

A failed replacement can leave jobs behind even though Farhelm could still ask the manager to stop them.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-1/f1` at `crates/farhelm-supervisor/src/service/core/host_restart.rs:887`.

Commit `299c194624fb6c2d9cd06334861c0801333b2b10` (extends create-2/l11 to terminal Restart)

service/core/host_restart.rs:819-845,887-909 under crates/farhelm-supervisor/src now sends pinned roots through
service/core.rs:17072-17095. A first-read error forces sweep and scope cleanup, but a second read failure at
service/sweep.rs:1511-1514,1647-1659 returns before either. Previously those Restart callers passed no root, avoiding
this early return. The new deleted-row test at host_restart.rs:2346-2358 assumes the root stays readable. Keep the
error, omit only the unreadable root and attempt both independent mechanisms. Startup can retry a recorded scope but
does not recover the lost unscoped identity.

Suggested bucket: other, reported cleanup failure.

Confidence: confirmed by source, survivor depends on transient failure.

Possible cover: consolidate with create-2/l11. R-XJFA6 may cover independent coinciding faults.

Proposed drop: none
