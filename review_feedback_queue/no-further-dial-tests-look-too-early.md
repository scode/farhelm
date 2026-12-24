# Tests that claim a host is never dialed or started again look too early to see it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Several tests are meant to prove that Farhelm leaves a host alone after an identity mismatch, a duplicate, a crash or a
shutdown, and that it does not keep restarting a stopped container. They look before a wrong attempt could have been
made. They would very likely still pass if Farhelm started doing those things.

## Details

Bucket: `other`. Test coverage only; no product defect behind it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-manager-2/f4`, `helm-manager-3/f1`, `helm-manager-4/f1`. Source and
contract analysis only, unless the text says otherwise.

Location: `crates/farhelm-helm/src/manager.rs:12441`

Dial counts. Each test moves paused time forward with `tokio::time::advance`, calls `tokio::task::yield_now()` once and
compares the dial count. The sites in `crates/farhelm-helm/src/manager.rs`:

- 12441-12447, identity mismatch (`an_identity_mismatch_freezes_the_host_and_writes_nothing`). It claims "a freeze is
  really frozen, not a slow retry loop". No sound window for this state was found in `manager.rs`, `hosts.rs`,
  `agent_requests.rs` or `tests/e2e/tcp_relays.rs` (searched by state name; the `hosts.rs` hits were not each read in
  full).
- 14389-14395, after an attach settles. The regression is less plausible here.
- 14747-14754, duplicate (`a_frozen_duplicate_never_dials_again_on_its_own`), the only test R-Y54PP names.
  `retry_clears_a_duplicate_once_the_other_entry_is_gone` (14547) backs it up with a timeout window of three re-probe
  intervals.
- 16219-16225, removed host. A stray actor would find its row gone.
- 16561-16567, dropped manager. `wait_for_closures` still catches a teardown that closes nothing, but not one that
  closes the connection and leaves the actor redialing.
  `dropping_a_host_handle_cancels_its_actor_without_cancelling_supervision` (16823) covers that at the handle level
  only. R-VW8GB names this test.
- 16622-16624, panicked actor (`a_panicking_actor_is_retired_rather_than_left_claiming_its_host`, "Nothing restarts it
  on a timer"). Nothing else is asserted after the clock jump.
- 16922-16928, reconcile after shutdown. The test also asserts an empty actor map twice.

Why they cannot see a dial: a pass that wakes from a timer first awaits `reload_row` (`manager.rs:4902`, 7253), which
goes through `Db::call` and `spawn_blocking` (`crates/farhelm-common/src/db.rs:325-340`), and only then enters
`connect_phase`. The blocking read finishes on another thread in real time, so one yield normally ends before the actor
resumes. A revival by timer would need its own registry read too (`retry_now`, then `revive`). If the Mismatch arm (5185
on) or the Duplicate arm waited on the re-probe timer like the Unreachable arm, these assertions would normally still
pass. The repository knows this trap: the doc of `saving_tunnels_does_not_nudge_an_identity_mismatch` (13774) says "a
dial count taken before the actor runs would also pass after a mistaken wake". R-Y54PP's third state, an ownership
refusal, has no sound window in 10127-16006 either.

Automatic starts. An automatic start is a spawned task that reads the registry (`lifecycle::change_locked`, `target`,
`list_hosts`) before the fixture counts it.

- `stopped_autostart_is_owned_once_and_retains_failure_across_unanswered_reads` (17962) asserts one start ("status
  retries cannot become start retries") as soon as the Stopped state is published. Its later wait for two starts can be
  satisfied by a wrong second start. A change that re-armed the attempt after an unanswered read but kept the failure
  text could pass; one that reset the whole episode would be caught.
- `stopped_container_waits_for_its_place_connection_before_starting` (17885) asserts zero starts as soon as the retried
  status check is logged, so a Retry that bypassed the place gate would not be seen. Its first zero-starts assertion
  follows a long wait and is sound.
- R-3B3G0 (`CONTRACT/environments-containers.md`) names both tests; R-JXX48
  (`crates/farhelm-helm/src/environment/CONTRACT.md`) names the second.

How to verify: make the Mismatch arm hold on the re-probe timer, or make a retired actor revive after
`REPROBE_INTERVAL`, and run the matching test; clear only `StoppedEpisode::attempted` on a Failed outcome and run the
autostart test. None of this was run.

Fix: use an observation window as `a_held_connection_dials_nothing_until_released` and
`a_restarted_helm_keeps_a_frozen_sign_in_waiting_for_retry` (11200) do: `tokio::time::sleep` over several intervals. On
a current-thread runtime a blocking task inhibits auto-advance from its creation to its release (tokio's
`runtime/blocking/schedule.rs`), so a sleep lets the store read and the dial finish inside the window, while `advance()`
is one clock change and one yield (`time/clock.rs`). Also assert that a retired host is still retired. For the panicked
actor the claim to test is that no timer revives it: registry edits do.

Confidence: confirmed from source that a dial needs a completed blocking read first. That the assertion wins the race
every time is likely, not measured.
