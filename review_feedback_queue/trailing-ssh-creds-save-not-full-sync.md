# Saving or revoking SSH host credentials commits without FULL sync, so power loss can restore revoked access

Reviewed commit: 15f6ee58e67e6c6eafc65fb8965855b14882030b

## TLDR

Removing or changing credentials assigned to an ordinary SSH host is acknowledged without a FULL-sync durability
barrier. After an OS crash or power loss, the helm can restart with the revoked credential still assigned to that host
and re-deliver it (or a later rotated secret under that name). Bucket uncertain between `highest` and `other` because
R-ZVRRD accepts WAL/NORMAL rollback outside R-7D4YH's enumerated list.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### HelmStore::save_host_credentials commits under WAL/NORMAL instead of FULL sync, so power loss can restore revoked SSH host credentials

Reviewer record `g03/f2` (finding); location: crates/farhelm-helm/src/store.rs:8670-8729 (commit 15f6ee58e).

**Reviewed commit**: 15f6ee58e67e6c6eafc65fb8965855b14882030b **Suggested bucket**: highest (uncertain — revoking
credential delivery to a remote SSH host is a trust revocation whose loss on power failure can later push a revoked or
newly rotated secret to that host, matching R-7D4YH's threat model; however R-ZVRRD accepts power-loss rollback for
commits outside R-7D4YH's enumerated list, so recording `highest` and flagging the boundary per Priority buckets)
**Confidence**: confirmed (source analysis) **TLDR**: Removing or changing credentials assigned to an ordinary SSH host
is acknowledged without a FULL-sync durability barrier; after an OS crash or power loss, the helm can restart with the
revoked credential still assigned to that host and re-deliver it (or a later rotated secret under that name) to the
host. **Details**:

- `crates/farhelm-helm/src/store/CONTRACT.md` (R-7D4YH) requires trust-revoking writes (host removal, all five host
  permissions, tunnel consent) to commit under `synchronous=FULL` (`call_full_sync_if`) "so a power loss cannot restore
  acknowledged trust revocations".
- `crates/farhelm-helm/src/store.rs:8670-8729` (`HelmStore::save_host_credentials`) uses `self.conn.call(...)`
  (WAL/NORMAL) rather than `self.conn.call_full_sync_if(true, ...)`, and `crates/farhelm-helm/src/store/CONTRACT.md`
  (R-7D4YH) was not updated to cover host credential revocation.
- **Failure route**:
  1. An ordinary SSH host `H` has GitHub token `gh` (or an endpoint token) assigned. The user revokes `gh` from `H` in
     Host settings (`PUT /api/hosts/{id}/credentials` with `None`), and receives `200 OK` (and if connected, "Saved and
     delivered").
  2. The helm machine suffers an OS crash or power loss before the WAL checkpoint fsyncs. Under `synchronous=NORMAL`,
     SQLite can drop the committed `credentials_json = NULL` transaction (and any subsequent delivery-record
     transactions).
  3. On reboot, `hosts.credentials_json` still selects `gh` for `H`. If `H` was disconnected when revoked (and had no
     matching stamp yet), `H` immediately receives `gh` on reconnect. Even if `H` was connected and its file was removed
     before the crash, the next time the user rotates `gh` in Settings → Credentials (believing `H` no longer uses it),
     Farhelm pushes the new rotated secret to `H`.
- **How to verify**: Inspect `store.rs:8673` (`self.conn.call`) vs `store.rs:8793,8840,8884,9021,9227`
  (`self.conn.call_full_sync_if`) and the trigger test `trust_revocations_commit_with_full_sync` (`store.rs:21243`).
- **Fix**: Switch `HelmStore::save_host_credentials` to `self.conn.call_full_sync_if(true, ...)` (or when
  clearing/changing any previously non-null credential), add it to `trust_revocations_commit_with_full_sync`, and list
  it in `crates/farhelm-helm/src/store/CONTRACT.md` (R-7D4YH). **possible_cover**: R-ZVRRD (accepts power-loss rollback
  of ordinary commits not listed in R-7D4YH) and R-0MBZD (macOS drive-cache limit); note however that R-7D4YH's stated
  principle specifically protects trust revocations. **proposed_drop**: none

### Triage notes

Recorded in `highest` per unattended bucket-uncertainty rules: revoking a host's access to credentials matches R-7D4YH's
revocation threat model, whereas R-ZVRRD accepts power-loss rollback for commits outside R-7D4YH's enumerated list.
Triage can lower it or clarify R-7D4YH.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g03/f2` (finding, verified), group `g03-ssh-creds-helm-store-api`, findings log line 2
