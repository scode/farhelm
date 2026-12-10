# Credential replacement failure reports a stale SSH host alias after a live alias edit

Reviewed commit: 15f6ee58e67e6c6eafc65fb8965855b14882030b

## TLDR

If you rename an SSH host's alias while a credential replacement is failing to deliver to that host, the delivery
failure report names the host's old alias instead of its current one.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Credential replacement failure reports stale host alias after live alias edit

Reviewer record `g04/f1` (finding); location: crates/farhelm-helm/src/provisioning/credential_delivery.rs:1562-1581
(commit 15f6ee58e).

**Reviewed commit**: 15f6ee58e67e6c6eafc65fb8965855b14882030b **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If the user sets, changes, or clears an ordinary SSH host's (or environment host's) alias while the host is
connected, and then replaces a credential used by that host whose delivery fails or times out, Settings reports the
failure under the host's old name (its previous alias or raw SSH destination) until the host reconnects. **Details**:

- `CredentialDelivery::register` (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:941`) captures
  `row.clone()` into `live.supervisors`, and `read_and_cache` (`credential_delivery.rs:2281`) / `record_saved_choices`
  (`credential_delivery.rs:1148`) store that dialed `HostRow` in `live.binding`.
- `CredentialDelivery::reported_host` (`credential_delivery.rs:1562-1581`) formats `DeliveryFailure::host` from
  `live.binding`'s cached `row.alias` (falling back to environment name or `row.destination`).
- Editing a host's alias via `POST /api/hosts/{id}/alias` (`crates/farhelm-helm/src/hosts.rs:1305-1317`) updates SQLite
  and calls `ConnectionManager::sync_registry`, which updates `handle.row` without reconnecting the host
  (`crates/farhelm-helm/src/manager.rs:2228-2246`). Neither `write_alias_locked` nor `sync_registry` updates
  `CredentialDelivery`'s cached `HostRow`.
- This violates R-SD8RV (`CONTRACT/hosts-connection.md`: "A host's optional alias replaces its destination everywhere
  except host details") and R-FP9RZ (`crates/farhelm-helm/src/manager/CONTRACT.md`: alias changes stay coherent across
  host views). Pre-existing for environment hosts, extended to ordinary SSH hosts in commit
  `15f6ee58e67e6c6eafc65fb8965855b14882030b`.
- **How to verify**: Connect an ordinary SSH host with a credential selected, update its alias via
  `POST /api/hosts/{id}/alias`, trigger a failing `PUT /api/credentials/{name}` push, and inspect
  `SavedCredential.delivery_failures[0].host` (it still shows the destination or pre-edit alias).
- **Fix**: Either read the host's current display name from `HelmStore` (or `ConnectionManager`) when constructing
  `DeliveryFailure`, or notify `CredentialDelivery` when `sync_registry` updates `handle.row.alias`. **possible_cover**:
  none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g04/f1` (finding, verified), group `g04-ssh-creds-helm-delivery`, findings log line 1
