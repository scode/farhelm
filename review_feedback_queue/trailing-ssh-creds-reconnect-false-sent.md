# Host credential save can report 'saved and sent' after a disconnect and failed reconnect delivery

Reviewed commit: 15f6ee58e67e6c6eafc65fb8965855b14882030b

## TLDR

If an SSH host disconnects while Save credentials is delivering (or was disconnected when Save ran) and reconnects
immediately with a failed credential delivery before the save reply is built, Host settings can show 'Credentials saved
and sent to this host.' even though delivery failed. Bucket uncertain between `highest` and `high`: both reviewers
leaned `high` because the host warning still appears, while a false confirmation after withdrawing a credential can
mislead the user into believing the host no longer holds it.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### PUT /api/hosts/{id}/credentials can return Connected with delivery_failure: null when delivery was cancelled/skipped and a rapid reconnect failed delivery or was Replaced

Reviewer record `g03/f4` (finding); location: crates/farhelm-helm/src/hosts.rs:816-825 (commit 15f6ee58e).

**Reviewed commit**: 15f6ee58e67e6c6eafc65fb8965855b14882030b **Suggested bucket**: high (misleading confirmation
"Credentials saved and sent to this host." when credential delivery actually failed or did not complete; note: could be
argued `highest` if a false confirmation on credential removal misleads the user into believing the host no longer has
the file, though the host's rail avatar, Host details, and attention list still surface `credential_warning` and
R-42X20/R-76Y51 already make removal best-effort) **Confidence**: confirmed (source analysis) **TLDR**: If an ordinary
SSH host disconnects mid-delivery (or was disconnected when Save credentials ran) and immediately reconnects before the
save finishes building its response, and the new connection's delivery fails, `PUT /api/hosts/{id}/credentials` replies
with `state: connected` and `delivery_failure: null` — causing Host settings to display "Credentials saved and sent to
this host." even though delivery failed. **Details**:

- `crates/farhelm-helm/src/hosts.rs:816-825` (`put_host_credentials`) calls
  `deliver_saved_host_credentials(&state, host, reply_by).await` (which delegates to `CredentialDelivery::push_host`)
  and then independently reads `host_view(&state, host).await` (two SQLite queries + `manager.snapshots()`), returning
  `SavedHostCredentials { host: view, delivery_failure }`.
- The GUI (`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:538-551, 738-740`, per R-KRECB and
  `hosts.rs:2019-2031`) decides between `"Credentials saved and sent to this host."` and
  `"Credentials saved. They will be sent the next time this host connects."` solely from
  `reply.delivery_failure.is_none()` and `matches!(reply.host.state, HostStateView::Connected { .. })`, ignoring
  `reply.host.credential_warning`.
- **Failure routes**:
  1. **Mid-delivery disconnect + immediate reconnect whose connect-time delivery fails**: `push_host`
     (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1478-1512`) captures generation `G1`. The connection
     drops: `HostActor::serve` (`manager.rs:6155-6162`) publishes `Connecting`, returns, and drops
     `_connected_resources` (`manager.rs:4696`), ending the lease. `push_host_one` wakes on `!state.is_current(G1)` and
     returns `None` (`credential_delivery.rs:1535`), so `push_host` returns `delivery_failure = None`. Because `serve`
     sets `active = true` (`manager.rs:4695`), the actor immediately dials a new connection `C2` (0 ms delay on attempt
     0). `C2`'s `connect_supervisor` runs `connect()`, which fails to deliver (e.g., supervisor refuses
     `SyncCredentialFile`), publishes `credential_warning = Some(...)`, and still transitions to `HostState::Connected`
     (nonfatal warning per R-HK5RP). `host_view(&state, host)` at `hosts.rs:817` then observes `state: Connected` and
     `credential_warning: Some(...)`, while `delivery_failure` is `None`. The GUI prints
     `"Credentials saved and sent to this host."`.
  2. **Disconnected save + reconnect with failed delivery before `host_view`**: Same outcome when `push_host` sees
     `active.count == 0` and immediately returns `None` (`credential_delivery.rs:1488`), and the host completes a
     reconnect whose connect-time delivery failed before `host_view` reads `manager.snapshots()`.
  3. **Overlapping lease `Replaced` during reconnect**: If `push_host_one` runs on an older lease while a newer lease is
     registered (`credential_delivery.rs:1727-1729`), `StepError::Replaced` maps to `Ok(None)` ->
     `delivery_failure = None`, even if the older connection is still published `Connected` (or the newer connection's
     delivery has not finished or failed).
- **Note on simple disconnect without reconnect**: Verified safe — `HostActor::serve` publishes `HostState::Connecting`
  (`manager.rs:6155`) _before_ returning and dropping `_connected_resources` (`manager.rs:4696`), so a plain disconnect
  without a subsequent reconnect cannot leave `host_view` in `Connected` after lease drop wakes `push_host_one`.
- **How to verify**: Splice a reconnect where `C1` drops while `PUT /api/hosts/{id}/credentials` is in `push_host` and
  `C2` rejects `SyncCredentialFile` with `InvalidRequest` before `host_view` runs; observe `SavedHostCredentials`
  returning `host.state.phase == "connected"`, `host.credential_warning == Some(...)`, and `delivery_failure == null`.
- **Fix**: Return an explicit delivery outcome from `push_host` (distinguishing `Delivered`, `Failed(reason)`,
  `NotConnected`, and `SupersededByReconnect`) rather than collapsing `Delivered` and `NotConnected`/`Cancelled` into
  `None`, and/or fall back to `view.credential_warning` (or wait for the newer lease's delivery within `reply_by`) when
  `view.state` is `Connected` and `push_host` did not confirm delivery. **possible_cover**: none **proposed_drop**: none

### push_host collapses delivered and cancelled/disconnected into None, letting a reconnect failure appear as 'saved and sent'

Reviewer record `g04/f5` (finding); location: crates/farhelm-helm/src/provisioning/credential_delivery.rs:1475-1556
(commit 15f6ee58e).

**Reviewed commit**: 15f6ee58e67e6c6eafc65fb8965855b14882030b **Suggested bucket**: high (narrow race window; could be
`other` given the host's rail/details still show `credential_warning`, or `highest` if a user relies on the confirmation
text when withdrawing a credential, though R-42X20/R-76Y51 make removal best effort) **Confidence**: confirmed **TLDR**:
If an ordinary SSH host disconnects mid-delivery during **Save credentials** (or connects just after a disconnected
save) and its reconnect delivery fails, Host settings can still display "Credentials saved and sent to this host" even
though the credentials were not delivered. **Details**:

- `CredentialDelivery::push_host` (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1475-1556`) returns
  `Option<String>` where `None` conflates four distinct outcomes: (1) delivery actually succeeded, (2) the host had no
  active lease (`lease.count == 0`, line 1483), (3) the lease ended mid-delivery
  (`active.wait_for(|state| !state.is_current(generation))`, line 1534, or `Err(_)` after lease end at line 1502), and
  (4) `apply` returned `Ok(None)` (no supervisor route or `Replaced` with a newer lease, line 1550).
- `put_host_credentials` (`crates/farhelm-helm/src/hosts.rs:816-824`) awaits `push_host` and then separately calls
  `host_view(&state, host).await` (an async SQLite + manager read) to assemble
  `SavedHostCredentials { host, delivery_failure }`.
- Because a failed `connect_supervisor` delivery is nonfatal (R-HK5RP / R-JP9V3), `HostActor::serve` still publishes
  `HostState::Connected` alongside `credential_warning: Some(...)`.
- Consequently, if the host disconnects mid-delivery (making `push_host` return `None`) or was disconnected (`push_host`
  returns `None`), and then reconnects with a failing `connect_supervisor` pass before `host_view` completes,
  `SavedHostCredentials` returns `host.state = Connected`, `host.credential_warning = Some(...)`, and
  `delivery_failure = None`.
- Per R-KRECB (`crates/farhelm-proto/src/gui_api/CONTRACT.md:239-241`), the GUI
  (`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:538-550`) distinguishes "sent" from "waiting to connect"
  solely via `delivery_failure.is_none()` + `matches!(reply.host.state, HostStateView::Connected { .. })`, ignoring
  `host.credential_warning`. It therefore renders `Saved::Sent { connected: true }` ("Credentials saved and sent to this
  host"), directly violating R-0GZCQ and the GUI contract's promise "never claim a delivery that did not happen".
- **How to verify**: Save host credentials while a host disconnects (cancelling `push_host_one` so it returns `None`),
  have the host immediately reconnect with a supervisor that refuses `SyncCredentialFile` before `host_view` reads
  `HostState::Connected`, and observe
  `SavedHostCredentials { host: Connected + credential_warning: Some(..), delivery_failure: None }`.
- **Fix**: Have `push_host` return a typed outcome distinguishing `Delivered` from `NotDelivered`
  (disconnected/cancelled) and `Failed(String)` — or in `put_host_credentials` when `push_host` did not itself deliver
  and `view` is `Connected` with `view.credential_warning.is_some()`, populate `delivery_failure` from
  `view.credential_warning` (or return an explicit delivery state in `SavedHostCredentials`). **possible_cover**:
  R-KRECB (crates/farhelm-proto/src/gui_api/CONTRACT.md) describes inferring sent vs offline from `host.state`, which is
  the exact assumption this race breaks; it does not accept reporting a failed delivery as sent. **proposed_drop**: none

### Triage notes

Both `g03/f4` and `g04/f5` suggested `high` and noted the `highest` boundary case (false confirmation when withdrawing a
credential). Recorded in `highest` per unattended bucket-uncertainty rules; triage can lower it to `high` given the
host's warning surface and R-42X20/R-76Y51's best-effort removal model.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g03/f4` (finding, verified), group `g03-ssh-creds-helm-store-api`, findings log line 10
- `g04/f5` (finding, duplicate), group `g04-ssh-creds-helm-delivery`, findings log line 9
