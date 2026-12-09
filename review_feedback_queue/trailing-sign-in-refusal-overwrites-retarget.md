# Sign-in freeze publication can overwrite a concurrent retarget and leave ownership refusal stuck

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

If you edit an SSH host's connection settings (or click Retry) at the moment the helm starts up, respawns that host's
actor, or settles a sign-in refusal, the host list can briefly pair the new destination with the old destination's
"Sign-in needed" state. Worse, if the old destination was already showing an ownership refusal ("owned by another helm")
and a retry hits sign-in needed right as you retarget the host, that old ownership refusal can stick to the new
destination: Retry will not clear it, and Probe, Setup, and Update are refused on the new host until you restart the
helm or edit the host again.

## Details

Bucket: `other` (borderline `high` only if triage treats the sticky ownership-refusal outcome as severe despite the
nanosecond no-`.await` race window; fail-closed, no security or data-loss route, recoverable by restarting the helm or
re-editing the host). Closes the discovery gap of trailing review `b2d540a8..0707b891` for commit
`502fb05324d94894535b0504111416c2c505c414` (#5204), run `da79a2ab-7b89-453e-9243-527eecdff747`.

### `HostActor::set_refusal` publishes with `PublishGuard::Always` without checking for a pending nudge or incarnation bump

Reviewer record `c08/f1` (finding, Turn 1 + Turn 2 synthesis); location: `crates/farhelm-helm/src/manager.rs:4471` (also
`4539-4548`, `4661-4666`), with sticky-`OwnedElsewhere` consequence verified during the independent drop check (verdict
`DISAGREE` against filtering under `FILTER.md`). Line numbers are against pinned tip
`0707b8918569d7e6cbfe7be26310413179fc1784`.

1. **Restored freeze (`crates/farhelm-helm/src/manager.rs:4433-4477`)**: `HostActor::run` reads `incarnation` at line
   4436 and awaits `self.reload_row().await` at line 4437 (blocking SQLite I/O). If a connection-settings edit commits
   and `ConnectionManager::sync_registry` (`manager.rs:2119-2172`) runs while `reload_row().await` is in flight or
   before line 4473, `sync_registry` replaces `handle.row` with the edited row, publishes `HostState::Connecting`, bumps
   `status.incarnation`, bumps fleet events, and sends `handle.nudge(true, None)`. The actor then reaches line 4471 with
   stale `row.sign_in_needed == true` and calls `self.set_refusal(HostState::SignInNeeded, 0)` (`manager.rs:4358-4370`),
   which passes `PublishGuard::Always` (line 4364) and ignores the bumped `incarnation`. `publish_refresh`
   (`manager.rs:6476-6560`) overwrites `Connecting` with `HostState::SignInNeeded` while `handle.row` already carries
   the new destination, and `wait_out_sign_in_freeze` (line 4474) holds that wrong pairing across the blocking SQLite
   write `self.store.clear_sign_in_needed(self.id).await` (line 4341) before looping to reload the edited row. A
   concurrent `retry_now` during initial `reload_row().await` causes the same spurious `SignInNeeded` transition before
   dialing.
2. **Live `AttemptOutcome::SignInNeeded` (`manager.rs:4661-4666`) and `known_owner_refusal` + `SignInNeeded`
   (`manager.rs:4539-4548`)**: `take_settled_outcome` (line 4516) checks `taken_nudge` once, with no `.await` before
   `set_refusal`, unlike `AttemptOutcome::Duplicate` (line 4682, which re-checks `taken_nudge`) or
   `AttemptOutcome::Skew` (line 4625, which passes `PublishGuard::WhileIncarnation(incarnation)`). If `sync_registry`
   retargets the host on another worker thread between line 4516 and `set_refusal`, `PublishGuard::Always` overwrites
   `Connecting` with `SignInNeeded` or the old destination's `OwnedElsewhere` on the new row across two blocking SQLite
   calls (`set_sign_in_needed`, which safely returns `Ok(false)` on `DialedAs` mismatch at `store.rs:9123-9150`,
   followed by `clear_sign_in_needed`). (`clear_sign_in_needed` cannot erase a newer freeze because only this single
   host actor calls `set_sign_in_needed`.)
3. **Sticky `OwnedElsewhere` on the retargeted destination (`manager.rs:4500-4550`, verified in drop check)**: On the
   `known_owner_refusal` + `SignInNeeded` path (`manager.rs:4539-4548`, and similarly `AttemptOutcome::OwnedElsewhere`
   at `manager.rs:4647-4660`), overwriting `Connecting` back to destination A's `HostState::OwnedElsewhere` does not
   self-correct on the next loop pass. `reload_row().await` reloads destination B without touching `self.status`, so
   `manager.rs:4500-4503` re-reads `self.status.borrow().state`, keeps `known_owner_refusal = Some(OwnedElsewhere)`, and
   `manager.rs:4508` passes `false` to `connect_phase`, suppressing `Connecting` and `WaitingForSignIn` publication
   (`manager.rs:4847-4863`, `5050-5059`, `5091-5093`). Whenever B does not immediately complete a supervisor hello (for
   example B is offline, still needs Setup, is stopped/suspended, or needs SSH sign-in), `manager.rs:4527-4550` fires
   again, re-publishes A's `OwnedElsewhere` on B, and parks indefinitely with no re-probe timer (and if B needed
   sign-in, line 4544 also persists `sign_in_needed = 1` on B while showing `OwnedElsewhere`).
   `ConnectionManager::nudge_now` (`manager.rs:3571-3610`) only sends a nudge without clearing `status.state`, so Retry
   re-parks in `OwnedElsewhere`, and `ProvisioningService::known_owner_refusal` / `require_update_trusted`
   (`crates/farhelm-helm/src/provisioning/service.rs:1045-1050`, `1646-1648`, `3036-3046`, `3398-3429`) refuse Probe,
   Setup, and Update until the helm restarts or the host is edited again.
4. **Contract and GUI effects**: Violates R-H7FQC (`crates/farhelm-helm/src/manager/CONTRACT.md:283-284`: "Publishing
   the non-connected state together with the new row means a hosts list can never pair an edited destination with the
   old connection's state"). On the pure `SignInNeeded` paths, if the GUI observes the transient `SignInNeeded` while
   tracking a provisioning run's sessions focus intent, `SignIn::retire_runs`
   (`crates/gui/farhelm-gui/src/sign_in.rs:230-235`) clears `intent.sessions`. Provisioning's `attach_supervisor`
   (`provisioning/service.rs:3836`) is fenced against concurrent retargets by `host_provision_lock`.

**How to verify**: Pause a freshly started actor with `sign_in_needed = true` between `reload_row().await`
(`manager.rs:4437`) and line 4471, run `update_ssh_destination` + `sync_registry`, release the actor, and observe
`HostState::SignInNeeded` published over the edited row before `clear_sign_in_needed` finishes. For the sticky
ownership-refusal path, pause between `take_settled_outcome` (`manager.rs:4516`) and `set_refusal` (`manager.rs:4539`)
while retargeting an `OwnedElsewhere` host to an unprovisioned destination, then observe `OwnedElsewhere` persist across
Retry and block Setup.

**Fix sketch**: Before publishing `SignInNeeded` at `manager.rs:4473`, check for a pending non-preserving nudge (without
letting a preserving provisioning nudge lift the freeze), and guard refusal publication in `set_refusal` (or its
restored and live callers at `4473`, `4539`, `4647`, `4662`) with `PublishGuard::WhileIncarnation(incarnation)` (as
`AttemptOutcome::Skew` already does at `manager.rs:4625`), skipping `wait_out_sign_in_freeze` / `next_nudge` when the
incarnation moved so an overtaken pass never overwrites a retargeted row.

Reviewer's suggested bucket: `other` (with `known_owner_refusal` sticky consequence added from independent drop check).

Confidence: `confirmed` (verified by source analysis at `502fb05324d94894535b0504111416c2c505c414` and tip
`0707b8918569d7e6cbfe7be26310413179fc1784`).

proposed_drop: none (commissioner proposed filtering under `FILTER.md`, "Rare, self-correcting glitches and imprecise
diagnostics"; independent drop check returned `DISAGREE` because of the sticky `OwnedElsewhere` consequence).

possible_cover: none
