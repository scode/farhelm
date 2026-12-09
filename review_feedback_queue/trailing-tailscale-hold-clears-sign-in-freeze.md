# Failed Tailscale mode edit on a frozen SSH host erases its persisted sign-in wait

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

If you toggle Tailscale SSH mode on an SSH host that is waiting in "Sign-in needed" and that save fails after the helm
parks the host connection (for example because a Podman container launch or recipe build referencing that host writes
concurrently, or because the database write fails), the helm erases the host's saved sign-in wait anyway and immediately
dials the unchanged host and prompts for sign-in again.

## Details

Bucket: `other`. Closes the discovery gap of trailing review `b2d540a8..0707b891` for commit
`502fb05324d94894535b0504111416c2c505c414` (#5204), run `da79a2ab-7b89-453e-9243-527eecdff747`.

### `hold_connection` wakes `wait_out_sign_in_freeze` with a non-preserving nudge and clears `hosts.sign_in_needed` before `set_ssh_tailscale` commits

Reviewer record `c08/f2` (finding, Turn 1 + Turn 2 synthesis); location: `crates/farhelm-helm/src/manager.rs:4340`
(caller `crates/farhelm-helm/src/hosts.rs:1051`). Line numbers are against pinned tip
`0707b8918569d7e6cbfe7be26310413179fc1784`.

- In `crates/farhelm-helm/src/hosts.rs:1018-1094` (`set_tailscale`), toggling `tailscale` calls
  `state.manager.hold_connection(host, HostState::Connecting { .. }).await` (lines 1049-1059) before committing
  `state.podman_places.set_ssh_tailscale(&state.store, &old, spec.tailscale).await` (lines 1068-1071).
- `ConnectionManager::hold_connection` (`crates/farhelm-helm/src/manager.rs:1895-1914`) wakes the actor with
  `handle.nudge(false, None)` (line 1913), a non-preserving nudge (`preserved_attempt = None`).
- When the host actor is parked in `HostActor::wait_out_sign_in_freeze` (`manager.rs:4327-4344`), that nudge wakes
  `wait_after_sign_in_stopped(nudge)` (line 4340), and lines 4341-4343 unconditionally run
  `self.store.clear_sign_in_needed(self.id).await`, setting `hosts.sign_in_needed = 0` in SQLite before
  `set_ssh_tailscale` has even started.
- Reachability of `set_ssh_tailscale` failing after `check_ssh_tailscale_edit` (`hosts.rs:1035`): `set_tailscale` holds
  `host_provision_lock(host)`, the `ssh_route_lock(host)` write guard, `host_write_lock(host)`, and (inside
  `podman_places.set_ssh_tailscale`, `crates/farhelm-helm/src/environment/podman_probe.rs:562-573`) `claim_publication`.
  Neither `HelmStore::register_pending_session_container` (`crates/farhelm-helm/src/store/podman.rs:655-706`, called
  from `crates/farhelm-helm/src/environment/mod.rs:216`) nor `HelmStore::update_recipe_place_state` (called from
  `crates/farhelm-helm/src/environment/podman/build.rs:646-722`) takes `host_provision_lock(place)`,
  `host_write_lock(place)`, or `claim_publication`. A concurrent container registration (`hosts.place_host = ?1`) or
  recipe place-state write (`tensorlake_recipes.state_json`) can commit between `check_ssh_tailscale_edit` and
  `set_ssh_tailscale` (`store.rs:8500`), causing `podman::refuse_referenced_place(&tx, host)`
  (`store/podman.rs:331-385`) to fail (as can any SQLite error).
- When `changed` is `Err(error)`, `hosts.rs:1087` calls `state.manager.release_hold(host, true)`. Because
  `wait_out_sign_in_freeze` already exited and cleared `hosts.sign_in_needed = 0` (and `restore_sign_in_freeze` was
  already taken on entry), the actor dials the unchanged host and opens an unsolicited sign-in question. Even if the
  helm restarts before `release_hold`, the persisted freeze has already been erased.
- Other non-test `hold_connection` callers checked and confirmed unaffected: `hosts.rs:956` (`retarget` cleanup on
  `reconcile.is_err()`, runs only after `podman_places.retarget` already committed the new destination and
  `sign_in_needed = 0`); `hosts.rs:1506` (`forget_host_locked`, gated on `removal_deletes_machine()`, which is `false`
  for `HostKind::Ssh` at `store.rs:1187-1191`); `provisioning/tensorlake_add.rs:480, 1016` and
  `environment/lifecycle.rs:98, 106, 110` (environment hosts only).
- This contradicts R-K0SBY (`CONTRACT/hosts-connection.md:638-640`), R-MX1T3
  (`crates/farhelm-helm/src/client/CONTRACT.md:378-380`), and R-SKZ9H
  (`crates/farhelm-helm/src/manager/CONTRACT.md:340-341`), which state that only an explicit retry or an edit of the
  host's connection settings lifts the freeze. Note that `hold_connection` already lifted the in-memory freeze before
  `502fb05324`; `502fb05324` extended that lift to clear the durable `sign_in_needed` column as well (which also puts it
  outside `FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics", since it writes a wrong durable
  state).

**How to verify**: Freeze an SSH host in `SignInNeeded` (`hosts.sign_in_needed = 1`), call
`hold_connection(host, Connecting)` followed by `release_hold(host, true)` without changing the row (or fail
`set_ssh_tailscale` between `check_ssh_tailscale_edit` and `set_ssh_tailscale`), and observe `hosts.sign_in_needed`
become `0` and the actor dial the unchanged host.

**Fix sketch**: In `wait_out_sign_in_freeze` (`manager.rs:4340-4344`), check `self.status.borrow().hold.is_some()` after
`wait_after_sign_in_stopped` returns: when woken by a manager hold, park under the hold without calling
`clear_sign_in_needed`, and after `release_hold` re-read the row and restore `SignInNeeded` if `row.sign_in_needed` is
still true (a successful `set_ssh_tailscale` already clears `sign_in_needed = 0` inside its own transaction at
`store.rs:8505`).

Reviewer's suggested bucket: `other` (narrow failure/race path during a Tailscale toggle on a frozen host; consequence
is losing the persisted freeze and getting an unsolicited sign-in prompt on the unchanged host, with no security or data
loss).

Confidence: `confirmed` (verified by source analysis at `502fb05324d94894535b0504111416c2c505c414` and tip
`0707b8918569d7e6cbfe7be26310413179fc1784`).

proposed_drop: none

possible_cover: none
