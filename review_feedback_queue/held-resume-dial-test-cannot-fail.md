# The test that Retry opens no connection during a Resume cannot fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing goes wrong for the user today. A test claims that pressing Retry while a sandbox is resuming cannot open a
second connection, but it would pass even if that protection were removed.

## Details

Bucket: `other`. Test quality only.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-3/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: the test a_held_connection_dials_nothing_until_released in manager.rs covers the shared
hold with a real observation window, so the gap is only this Resume path's own claim.

Location: `crates/farhelm-helm/src/tensorlake/hosts_tests.rs:2980`.

`lifecycle_resume_holds_its_direction_until_the_api_finishes` says "its request cannot open a transport while held". It
reads fleet.dials(host), awaits `retry_now`(host) and asserts the count is unchanged on the next line. (1) `nudge_now`
(`crates/farhelm-helm/src/manager.rs`) does its store write before the nudge and returns straight after handle.nudge, so
on this test's default current-thread runtime the actor has not been polled when the count is read. (2) The fake sandbox
is still Suspended there, and an actor that ignored the hold would ask for status first and not dial a suspended sandbox
(R-7KD19). The Suspend twin uses a Running sandbox and awaits a DELETE before reading the count. Not executed. Fix:
assert that no status call reached the fake API during the hold after letting the actor run, before releasing the gate.

Confidence: confirmed from source.

Possible cover: the test `a_held_connection_dials_nothing_until_released` in `manager.rs` covers the shared hold with a
real observation window, so the gap is only this Resume path's own claim.
