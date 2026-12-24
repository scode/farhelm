# The test for repairing a leftover 'Sign-in needed' mark passes without the repair

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The helm repairs a leftover 'Sign-in needed' mark so that a host the user already retried does not come up stuck waiting
at the next start. The one test for that repair uses Retry, which clears the mark itself, so it would still pass if the
repair were deleted.

## Details

Bucket: `other`. Test coverage only; the repair is present and reads correctly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-manager-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/manager.rs:11889`

`a_stale_persisted_freeze_is_cleared_on_the_next_pass` (`manager.rs:11889`) connects a host, sets `sign_in_needed` on
its row behind the actor's back, calls `retry_now`, waits for one more dial, and waits for the row to read unfrozen. Its
doc says it checks that 'the actor's next pass (here, the one a retry starts)' clears the mark, that is,
`HostActor::lift_stale_sign_in_freeze` (4795, sole call site 4986). But `retry_now` goes through `nudge_now` (from
3843), which for a live actor and a non-provisioning nudge calls `store.clear_sign_in_needed`(host) before it sends the
nudge (3873-3879). The host is connected, so it is live, and the row is already clean when the actor reloads it. With
`lift_stale_sign_in_freeze` removed, the actor would read an unfrozen row, dial, and both assertions would hold.

The test's other claim, that a set column does not freeze an actor that is not in the freeze, is masked the same way:
the pass never sees the set column. `crates/farhelm-helm/src/client/CONTRACT.md` lists this test as enforcing R-MX1T3.
No other test reaches the repair: a grep of `manager.rs`, `store.rs` and `hosts.rs` finds the column set by hand at only
five places (one is the shared startup helper at 11400); every other test using it leaves through a restore, an edit, a
revival or a nudge, each of which clears the column before the actor could find it stale.

How to verify: delete the call at 4986 and run the test (not run here).

Fix: start the next pass with something that does not clear the column, for example `transport.kill_connections()` after
marking the row, then wait for the redial and for the row to read unfrozen.

Confidence: confirmed by source; not executed.
