# Failed take-over credential settlement is never retried on later reconnects and hides managed-host failure

Reviewed commit: 15f6ee58e67e6c6eafc65fb8965855b14882030b

## TLDR

When Farhelm takes over a supervisor from another helm and the take-over credential settlement fails or times out, it
clears the pending-settlement flag anyway so later reconnects never retry clearing stale credential stamps or files; on
managed SSH and environment hosts, that failed stamp reset also shows no host warning. Note: best-effort bounded removal
on the local host during the take-over connection itself is covered by R-QXX9C and R-VFXDK; this item covers the
uncovered remainder.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### HostActor::connected_resources clears settle_pending even when settle_take_over fails or times out, leaving old credential files or stamps unretried on next reconnect

Reviewer record `g03/f3` (finding); location: crates/farhelm-helm/src/manager.rs:5401-5408 (commit 15f6ee58e).

**Reviewed commit**: 15f6ee58e67e6c6eafc65fb8965855b14882030b **Suggested bucket**: highest (credential files left
behind on local host or stale stamps retained after take-over; proposed drop as explicitly spec-accepted by R-VFXDK and
R-QXX9C) **Confidence**: confirmed (source analysis) **TLDR**: After taking over a supervisor from another helm, if the
take-over credential settlement fails or times out (for example due to a transient error or timeout while clearing
stamps or removing files on the local host), Farhelm logs a warning and clears the pending settlement flag, so
subsequent reconnects do not retry the settlement and may leave stale credential files in place. **Details**:

- At `crates/farhelm-helm/src/manager.rs:5401-5408` (`HostActor::connected_resources`),
  `delivery.settle_take_over(row, &client).await` returns `()` on both success and failure/timeout, and
  `self.settle_pending.store(false, Ordering::SeqCst)` runs unconditionally immediately afterwards. Only cancellation of
  the `connected_resources` future before `settle_take_over` returns preserves `settle_pending = true`.
- If the local host's `settle_take_over` hits a transient transport drop or timeout on `sync_credential_file(..., None)`
  (`credential_delivery.rs:1014-1047`), or if a managed host's `forget_delivered_files` hits a timeout/DB error
  (`credential_delivery.rs:1003-1013`), `settle_pending` is still cleared to `false` and the next connection will not
  retry.
- **How to verify**: Inspect `manager.rs:5401-5408` and `credential_delivery.rs:998-1049`.
- **Fix**: None required if proposed drop is accepted; otherwise return a retry-needed result from `settle_take_over`
  when a transient transport/DB failure occurred before completion. **possible_cover**: R-VFXDK
  (`crates/farhelm-helm/src/credentials/CONTRACT.md`), R-QXX9C (`CONTRACT/environments-credentials.md`)
  **proposed_drop**: Explicitly spec-accepted by R-VFXDK and R-QXX9C (both state the exact trigger, consequence, and
  rationale in detail). Verbatim citations:
- `crates/farhelm-helm/src/credentials/CONTRACT.md` (R-VFXDK, lines 360-364): "Either step is best effort and bounded by
  the command timeout of one delivery pass, because it runs before the host is shown connected: the stamp reset, its
  wait for the host's delivery lock included, or the two removals together, which are sent side by side so one that is
  never answered does not keep the other from being tried. A failure or a timeout is logged with fixed text and does not
  fail the connection, and leaves the old stamps (so the pass may skip a file it should have rewritten) or the old file
  in place."
- `CONTRACT/environments-credentials.md` (R-QXX9C, lines 344-348): "A removal that fails or does not finish is logged on
  the helm and leaves the file in place; nothing shows it, since the local host has no credentials of its own for a
  warning to describe."

### Failed or timed-out take-over credential settlement leaves another helm's files active with only a helm log warning

Reviewer record `g04/f4` (finding); location: crates/farhelm-helm/src/provisioning/credential_delivery.rs:998-1049
(commit 15f6ee58e).

**Reviewed commit**: 15f6ee58e67e6c6eafc65fb8965855b14882030b **Suggested bucket**: highest **Confidence**: confirmed
**TLDR**: After taking a supervisor over from another helm, if resetting the delivery stamps (for an ordinary SSH or
environment host) or removing the credential files (for the local host) fails or times out within one command timeout,
Farhelm logs a warning and clears the pending take-over settlement anyway; the host connects with another helm's
credential files potentially still active on disk and no UI warning. **Details**:

- `CredentialDelivery::settle_take_over` (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:998-1049`) bounds
  `forget_delivered_files` (for managed hosts) and both `sync_over_connection` removals (for the local host) to
  `self.budget`, logs `warn!` on failure or timeout, and returns `()`.
- The caller (`HostActor::connected_resources` in `crates/farhelm-helm/src/manager.rs:5401-5408`) then clears
  `settle_pending = false` unconditionally.
- On an ordinary SSH host, stale stamps can cause the following `connect` pass to skip rewriting or removing files
  another helm left; on the local host, files another helm delivered stay in the supervisor state directory and are
  injected into new sessions without any UI warning. **possible_cover**: R-VFXDK
  (crates/farhelm-helm/src/credentials/CONTRACT.md), R-QXX9C (CONTRACT/environments-credentials.md) **proposed_drop**:
  Explicitly spec-accepted by R-VFXDK (`crates/farhelm-helm/src/credentials/CONTRACT.md:360-364`) and R-QXX9C
  (`CONTRACT/environments-credentials.md:344-347`). Verbatim text of R-VFXDK: "Either step is best effort and bounded by
  the command timeout of one delivery pass, because it runs before the host is shown connected: the stamp reset, its
  wait for the host's delivery lock included, or the two removals together, which are sent side by side so one that is
  never answered does not keep the other from being tried. A failure or a timeout is logged with fixed text and does not
  fail the connection, and leaves the old stamps (so the pass may skip a file it should have rewritten) or the old file
  in place." Verbatim text of R-QXX9C: "A removal that fails or does not finish is logged on the helm and leaves the
  file in place; nothing shows it, since the local host has no credentials of its own for a warning to describe."
  Reported as `finding` with `proposed_drop` because leaving another helm's credentials active on a host could be in
  `highest`.

### Triage notes

Independent drop check `DR-01` returned `DISAGREE` (with a narrow covered slice). Covered slice: on the **local host**
during the take-over connection itself, R-QXX9C + R-VFXDK explicitly accept a failed or timed-out removal as
best-effort, bounded by one delivery-pass timeout and logged without failing the connection or showing a UI warning.
Uncovered remainder recorded here: (1) `manager.rs:5407` unconditionally clears `settle_pending` even on failure/timeout
so _later reconnects_ never retry; (2) for _managed_ SSH and environment hosts, R-QXX9C's log-only exception applies
only to the local host, so module rule R-VFXDK cannot waive managed-host warning promises (R-WTKZZ, R-JP9V3, R-0GZCQ)
under R-STXSN.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g03/f3` (finding, verified), group `g03-ssh-creds-helm-store-api`, findings log line 5
- `g04/f4` (finding, duplicate), group `g04-ssh-creds-helm-delivery`, findings log line 4
