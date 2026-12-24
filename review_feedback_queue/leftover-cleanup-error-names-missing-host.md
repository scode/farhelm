# A failed leftover sandbox cleanup tells the user to remove a host that does not exist

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In Settings, under Sandboxes not on this helm, a cleanup that fails while waiting for the sandbox to terminate says "The
host stays in the list until its sandbox is deleted; remove it again to retry" or "remove the host again in a moment". A
leftover by definition has no host entry, so the advice names something the user cannot find; the working action is
Retry cleanup.

## Details

Bucket: `other`. Wrong recovery advice, but the row still offers Retry cleanup, which works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: none; R-M4MM3 offers Retry cleanup and R-0GZCQ requires an actionable error. FILTER.md's
rare, self-correcting glitches filter covers misleading messages with a rare trigger, but a termination slower than 30
seconds is not shown to be rare.

Location: `crates/farhelm-helm/src/tensorlake/orphans.rs:292`.

`sweep_orphan` (`orphans.rs:281-306`) calls `super::hosts::wait_until_terminated` (`orphans.rs:292`). That helper words
its errors for host removal: `hosts.rs:741-748` (timeout after the termination wait) and `hosts.rs:767-775`
(`api_failure`, any `get_sandbox` error during the poll). `delete_orphan` stores `error.to_string()` as
`OrphanCleanup::Failed`.reason (`orphans.rs:263-269`) and the route returns the same text (`orphans.rs:357`). The other
calls in the sweep return the plain TensorlakeError, so only this step is mis-worded. Verify by reading those lines, or
with a fake whose `get_sandbox` fails after terminate. Fix: let the caller supply the wording, or return a neutral error
from the wait and word it at each caller.

Route: Settings > Tensorlake > Sandboxes not on this helm > delete, with Tensorlake slow to terminate (over the
termination wait) or failing one status read.

Confidence: confirmed from source; not executed.

Possible cover: none; R-M4MM3 offers Retry cleanup and R-0GZCQ requires an actionable error. `FILTER.md`'s rare,
self-correcting glitches filter covers misleading messages with a rare trigger, but a termination slower than 30 seconds
is not shown to be rare.
