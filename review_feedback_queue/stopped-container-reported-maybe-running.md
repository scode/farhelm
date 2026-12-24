# A container Podman stopped but failed to remove is reported as possibly still running

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Podman stops a container but then fails to delete it, Farhelm tells the user that the container may still be
running, although it knows that it stopped.

## Details

Bucket: `other`. An imprecise warning. Its advice (check with podman ps -a, remove what is left) is still right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-teardown-2/c1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-AB8JM ('The ordinary scope and process cleanup follows even if Podman cannot confirm
completion') does not address the notice.

For a container started with --rm, stop() returns the result of 'podman rm --ignore' even after 'podman stop' succeeded
or inspect answered exited (crates/farhelm-supervisor/src/service/sweep/podman.rs, end of stop()). That false lands in
podman_failures, and podman_notice (crates/farhelm-supervisor/src/service/sweep.rs:52-68) says Farhelm 'could not
confirm that Podman stopped' it, 'so they may still be running'. R-78MJ0
(crates/farhelm-supervisor/src/service/sweep/INTERNALS.md) says 'A failed or timed-out stop still counts as success if
Podman reports the container absent or confirms it stopped.' The test table pins the opposite for stop 125, inspect
exited, rm 125 (podman/tests.rs, stop_checks_failed_state_and_finishes_auto_removal, expecting false), so the test and
the rule it enforces disagree.

How to verify: read stop() with those three results.

Fix: report stopped and removed separately and word a removal failure as a leftover stopped container, or treat it as
success and change the test rows.

Confidence: confirmed by source reading; not run.

Possible cover: R-AB8JM, 'The ordinary scope and process cleanup follows even if Podman cannot confirm completion', does
not address the notice.
