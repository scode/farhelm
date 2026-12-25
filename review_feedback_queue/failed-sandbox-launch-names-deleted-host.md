# A failed sandbox launch tells the user to act on a host that Farhelm has already deleted

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Tensorlake cannot start a new session's sandbox (no capacity, say), the user reads 'Not launched. Tensorlake
terminated this sandbox: no_capacity. Delete this host and add a new one' or 'Not launched. Tensorlake did not start the
sandbox within 15 minutes; run setup again'. Farhelm has already deleted that host, and a session launch has no setup to
run again. The remedy is just to launch again.

## Details

Bucket: `other`. Wrong advice after a failed launch; nothing is lost and launching again works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-2/l13`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: none found. R-0NTQR makes the run's message the whole text to show, and R-DS5H8 asks for
'Not launched.' with the reason.

Location: `crates/farhelm-helm/src/tensorlake/hosts.rs:534`.

`create_recorded` serves both standalone Add and session launches. It chooses its wording by `row.is_session_owned()`
only for Suspending (`hosts.rs:539-540`), where the comment gives the reason: a failed launch tries to delete the
sandbox before showing the error. The Terminated arm (534), the Suspended/ResumeFailed arm (535) and the timeout (546)
use standalone advice for both. `environment_session_steps` passes the error through unchanged
(`provisioning/tensorlake_add.rs`, `provider.create(...).await?`), and `finish_session_launch` removes the host and
formats 'Not launched. {error:#}'. For standalone setup, `execute_tensorlake_add` also appends '; run setup again to
continue', so the Terminated text gives two contradictory remedies there and the other two repeat themselves.

Route: launch a session in a new Tensorlake sandbox while Tensorlake has no capacity. The create client gives up at 600
s (`http.rs` CREATE_TIMEOUT), the sandbox is found by name as pending, and the wait ends as Terminated with a reason or
times out.

Tests: `suspending_during_creation_only_suggests_resume_for_a_retained_host` (`hosts_tests.rs`) states the general
principle in its doc but checks only the Suspending arm.

Fix: choose the remedy by session ownership in all three arms and leave 'run setup again' to the caller that appends it.

Confidence: confirmed by source.

Possible cover: none found. R-0NTQR makes the run's message the whole text to show, and R-DS5H8 asks for 'Not launched.'
with the reason.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds two more messages on the same
launch path that give advice meant for Add host. Neither is among the arms listed above or in the plan
`replaced-key-keeps-sandboxes`.

In `ensure_prepared`, a recipe disk that has become smaller than the prepared snapshot fails with "the prepared snapshot
needs at least N GB disk; choose a larger host" (`crates/farhelm-helm/src/tensorlake/hosts.rs:300-304` at that commit).
A session launch chooses no host: the size belongs to the recipe. The advice should be to increase the recipe's disk
size or rebuild its snapshot in Settings.

In `create_recorded`, a create without a source fails with "the sandbox disappeared before setup; run setup again"
(`crates/farhelm-helm/src/tensorlake/hosts.rs:493`). A session launch has no setup to run again. How a session launch
would reach this arm was not established.

The review also confirms the three arms already listed, now at lines 553, 554 and 565. All of this was read in source
and not run.

Remaining scope (2026-12-25): the plan `sandbox-setup-recovers` settled the Suspended/ResumeFailed arm. A session launch
now gets its own text for both suspension arms where the environment provider's create returns the error, and setup
keeps the advice to resume. The choice goes by who called, not by `row.is_session_owned()`: Hosts can run setup again on
a sandbox that a failed launch left behind, and that sandbox is kept. The Terminated arm, the timeout and the two added
messages remain. The test is now `a_suspension_during_creation_suggests_resume_only_where_the_sandbox_is_kept`.
