# No test covers a host task that crashes while its host is connected

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the background task that looks after a host crashes while the host is connected, Farhelm must stop sending actions
down that dead connection. The code does this today. The tests named for the rule crash or stop only after the
connection is already gone, so none would notice if it stopped.

## Details

Bucket: `other`. Test coverage only; the shipped code is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-manager-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/manager.rs:16585`

R-VHDXM (`crates/farhelm-helm/src/manager/CONTRACT.md`) gives as its reason a task that died mid-connection and left the
entry reading connected with a routable client. The code is in the supervising task: `withdraw_connection` and
`retire_withdrawn` at `manager.rs:2561-2573`. The rule names two tests. (1)
`a_panicking_actor_is_retired_rather_than_left_claiming_its_host` (`manager.rs:16585`) says in its docs that it protects
'least of all a Connected one with a live-looking client', and asserts that no client is published. Its fixture sets
`panic_on_dial` from the start, and that panic fires inside the scripted transport's connect (`manager.rs:9826`), before
any client has ever been published, so the assertion holds whatever the supervising task does. (2)
`a_refresh_for_a_deleted_row_ends_the_connection_and_retires` (`manager.rs:15506`) starts connected, but serve's own
exit publish (`manager.rs:6907-6914`) clears the client before the actor reaches the row reload that ends it. Every
other use of a scripted panic in the crate (grep `panic_on_dial`) is the same dial-time panic, in this harness or in
`rest_harness.rs:459-460`. `replacing_a_dead_actor_retires_its_unretired_client` (`manager.rs:16382`) covers the
replacement path, not the supervising task's own retirement. So removing `withdraw_connection` or `retire_withdrawn` at
2561-2573 should fail none of these tests.

Verify by reading the fixtures.

Fix: add a scripted panic that fires while serving (for example on ListSessions through a test hook in the actor, or at
the existing refresh gate), hold a clone of the published client, then assert Retired, no client in the status, and that
the peer sees the close.

Confidence: likely; confirmed for the tests read, with the unverified premise that no test elsewhere kills a serving
actor by a means other than `panic_on_dial`. No test was run or mutated.
