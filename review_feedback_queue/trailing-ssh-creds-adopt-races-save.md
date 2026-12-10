# Adopting a new SSH host identity can race an in-flight credential save and deliver pre-adoption credentials

Reviewed commit: 15f6ee58e67e6c6eafc65fb8965855b14882030b

## TLDR

If saving an SSH host's credentials overlaps with adopting a new host identity on that host entry, the save can either
poison the newly adopted host's in-memory credential selection snapshot or commit pre-adoption credentials after
adoption's reset so Farhelm delivers them to the newly adopted machine. Bucket uncertain between `highest` and
`high`/`other` depending on whether an in-flight save is meant to be excluded from adoption's reset.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### ConnectionManager::adopt omits host_write_lock, letting PUT /api/hosts/{id}/credentials race adoption and corrupt snapshot or persist pre-adoption credentials

Reviewer record `g03/f1` (finding); location: crates/farhelm-helm/src/manager.rs:3395-3516 (commit 15f6ee58e).

**Reviewed commit**: 15f6ee58e67e6c6eafc65fb8965855b14882030b **Suggested bucket**: highest (uncertain — Interleaving A
is `other`/`high` correctness, while Interleaving B can deliver pre-adoption credentials to a newly adopted install if
an owned-task save races `adopt`, depending on whether R-MXNY1's R-NQMYN exception excludes in-flight credential saves;
recording `highest` per Priority buckets uncertainty rule) **Confidence**: confirmed (source analysis) **Turn 2
refinement (reachability check)**: Verified across the entire workspace that no CLI command, agent request
(`agent_requests.rs`), or background helm path writes `hosts.credentials_json` or invokes `adopt`/`adopt_identity` — the
only entry points are `PUT /api/hosts/{id}/credentials` and `POST /api/hosts/{id}/adopt` (`lib.rs:776,788`). Because the
desktop GUI uses the ordered UI channel (R-17MA0), concurrent execution of the two routes in shipped code requires
either (a) a UI-channel disconnect/reconnect while `PUT /api/hosts/{id}/credentials` continues on its owned task
(`middleware::own_state_change`, R-KZ4DG) followed by `POST /api/hosts/{id}/adopt` on the new channel, or (b) concurrent
direct HTTP API calls. Both Interleaving A (poisoning `live.binding` on the adopted host's new connection via
`record_saved_choices` after `adopt` + reconnect, violating R-M6FBY, R-VWMFB, R-GNCXH, R-MWEF5) and Interleaving B
(in-flight `save_host_credentials` committing after `adopt_identity` resets `credentials_json = NULL`) remain confirmed
on that route. **TLDR**: If saving an ordinary SSH host's credentials overlaps with adopting a new host identity (for
example when a save continues on its helm-owned task across a UI-channel reconnect while the user clicks Adopt), the
save can either poison the newly adopted host's in-memory credential selection snapshot or commit pre-adoption
credentials after adoption's reset so they are delivered to the newly adopted machine. **Details**:

- `crates/farhelm-helm/src/hosts.rs:794-815` (`put_host_credentials`) acquires
  `state.manager.host_write_lock(host).await` around `store.save_host_credentials`, `delivery.record_saved_choices`, and
  `events.bump()` specifically to serialize with the host's other registry writes (R-M6FBY: "the save serializes with
  the host's other registry writes").
- However, `crates/farhelm-helm/src/manager.rs:3395-3516` (`ConnectionManager::adopt`) never acquires
  `self.host_write_lock(host)` before calling `self.store.adopt_identity(...)` (line 3427, which resets
  `hosts.credentials_json = NULL` and clears state-file stamps), `delivery.forget(host)` (line 3498),
  `self.events.bump()` (line 3503), and `self.retry_now(host)` (line 3508).
- **Interleaving A (commit before adopt, snapshot update after reconnect)**:
  1. `put_host_credentials` acquires `host_write_lock`, commits `save_host_credentials(host, C)` at `hosts.rs:797`, and
     yields before `hosts.rs:808`.
  2. `ConnectionManager::adopt` runs unblocked, commits `adopt_identity` (`credentials_json = NULL`), calls
     `delivery.forget(host)`, and triggers `retry_now(host)`.
  3. The host connects to the newly adopted install; `connect_supervisor`
     (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:971-983`) registers a new `Entry` and lease, and
     `read_and_cache` (`credential_delivery.rs:2275-2285`) snapshots `saves = 0` and reads `NULL` from SQLite.
  4. `put_host_credentials` resumes at `hosts.rs:808` and calls `delivery.record_saved_choices(host, C)`. Because the
     newly adopted host has an active lease with a supervisor route, `record_saved_choices`
     (`credential_delivery.rs:1156-1157`) increments `live.saves` to 1 and sets `live.binding = Some((row, C))`.
  5. `read_and_cache` finishes reading `NULL`, sees `live.saves != saves` (`1 != 0`), and skips updating `live.binding`,
     leaving the adopted host's snapshot poisoned with pre-adoption choices `C`.
  6. Any subsequent catalog replacement (`PUT /api/credentials/{name}`) for a credential in `C` selects this host
     (`credential_delivery.rs:1300`), advances `live.attempt` via `entry.begin_push` (`credential_delivery.rs:1401`),
     then re-reads `NULL` and exits without calling `entry.warning` — suppressing any active earlier warning (violating
     R-MWEF5) — and if `reply_by` expires while waiting for the host lock, `reported_host`
     (`credential_delivery.rs:1562-1581`) falsely reports the adopted host as a failed delivery. Violates R-M6FBY,
     R-VWMFB, R-GNCXH, and R-MWEF5.
- **Interleaving B (in-flight save commits after `adopt_identity`)**:
  - Because `put_host_credentials` runs on an owned task (`middleware::own_state_change`) and does not reject
    `IdentityMismatch` or check `host_identity`, an owned save still running across a UI-channel reconnect can commit
    `save_host_credentials` right after `adopt_identity` resets `credentials_json = NULL`, causing `adopt`'s `retry_now`
    reconnect to deliver the old install's chosen credentials to the newly adopted install (tension with R-NQMYN vs
    R-MXNY1's in-flight allowance).
- **How to verify**: Write a concurrency test holding `put_host_credentials` between `save_host_credentials` and
  `record_saved_choices` while `adopt` runs and reconnects, and observe `delivery.snapshot_uses(host, "gh")` remaining
  `true` even though `hosts.credentials_json` is `NULL`.
- **Fix**: Acquire `self.host_write_lock(host)` in `ConnectionManager::adopt` (checking lock ordering with
  `podman_places.lock_claim_publication()`, which is only acquired in `adopt` and never inside `host_write_lock`) across
  `store.adopt_identity`, status settlement, and `delivery.forget(host)` (before `retry_now`). To also prevent
  Interleaving B, optionally refuse `put_host_credentials` when the host is in `IdentityMismatch` or bind credential
  saves to the observed `host_identity` if desired under R-NQMYN. **possible_cover**: R-MXNY1 (only potentially for
  Interleaving B, not Interleaving A — and R-MXNY1 explicitly lists R-NQMYN as an exception) **proposed_drop**: none

### Triage notes

Recorded in `highest` per unattended bucket-uncertainty rules: Interleaving A alone is an `other`/`high`
snapshot-corruption bug, while Interleaving B can deliver pre-adoption credentials to a newly adopted host if an
owned-task save races `adopt`, depending on whether R-MXNY1's R-NQMYN exception excludes in-flight saves. Triage can
lower it if that interleaving is unreachable or excluded.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g03/f1` (finding, verified), group `g03-ssh-creds-helm-store-api`, findings log line 11
