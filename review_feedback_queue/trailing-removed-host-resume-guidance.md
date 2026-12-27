# A new container that exits just after launch still directs the user to Resume a removed host

Reviewed commit: e777422edd43c3b42703e3a92d7a840a9257a2fe

## TLDR

If Podman starts the container but its first process exits immediately, the failed launch can recommend Resume after
Farhelm has deleted the container.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l7` at `crates/farhelm-helm/src/environment/podman.rs:1689`.

Commit `e777422edd43c3b42703e3a92d7a840a9257a2fe` (incomplete fix, fallback advice predates it)

crates/farhelm-helm/src/environment/podman.rs:650 uses detached run. A successful ID followed by exited in the separate
inspection at 1631-1642 sets created but leaves run_error empty. Lines 1689-1693 still suggest Resume.
crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1388 preserves that text even on successful cleanup. The injected
failure at provisioning/session_launch_failure_tests.rs:839 covers only run errors. Trace OK run then non-running
inspection and successful cleanup. For newly created containers report early exit and direct the user to fix the recipe
or retry launch. Reserve Resume for retained resumable hosts.

Suggested bucket: other, misleading action after failed launch.

Confidence: confirmed by source for detached process exit before inspection, no execution.

Possible cover: R-RQ73C permits cleanup, R-0GZCQ requires an actionable error.

Proposed drop: none
