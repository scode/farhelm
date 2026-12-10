# Replaced credential delivery on an older lease reports success before the newer lease delivers

Reviewed commit: 15f6ee58e67e6c6eafc65fb8965855b14882030b

## TLDR

When an SSH host credential save or replacement runs on an older connection that the supervisor fences as Replaced while
a newer connection lease is live, Farhelm stops the pass and reports no delivery failure and no host warning — so Save
can report success even though the newer lease has not delivered yet and may be cancelled before delivering, leaving a
withdrawn credential on the host until a later connection.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Replaced delivery on an older lease reports success to Save when a newer lease is live, even if the newer lease is cancelled before delivering

Reviewer record `g04/f2` (finding); location: crates/farhelm-helm/src/provisioning/credential_delivery.rs:1718-1743
(commit 15f6ee58e).

**Reviewed commit**: 15f6ee58e67e6c6eafc65fb8965855b14882030b **Suggested bucket**: highest **Confidence**: confirmed
**TLDR**: When an ordinary SSH host's credential save or replacement runs on an older connection that the supervisor
fences as `Replaced`, and a newer connection lease has registered in the meantime, Farhelm stops the pass and reports no
delivery failure (`delivery_failure: None`) and no host warning, even though the newer lease has not delivered yet and
may be cancelled before delivering (leaving a withdrawn credential on disk until a later connection). **Details**:

- In `CredentialDelivery::step_failure` (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1730-1743`),
  `StepError::Replaced` on `DeliveryTransport::Supervisor { lease, .. }` returns `None` whenever
  `entry.has_newer_route(*lease)` is true.
- `CredentialDelivery::apply` (`credential_delivery.rs:1680-1715`) converts `None` into `Ok(None)`, causing
  `push_host_one` (`credential_delivery.rs:1550`) and `push_one` (`credential_delivery.rs:1435`) to return `None`
  without reporting a failure to the save caller or publishing a host warning.
- If the newer lease's `connect_supervisor` hook is cancelled before its pass runs (e.g. Retry, Suspend, or host edit),
  the slot's stamp remains unknown and no warning or save failure is shown until the next connection's pass runs.
  **possible_cover**: R-0FYHC (crates/farhelm-helm/src/credentials/INTERNALS.md) **proposed_drop**: Spec-accepted by
  R-0FYHC in `crates/farhelm-helm/src/credentials/INTERNALS.md:108-115` (and pinned by test
  `a_replaced_answer_on_an_older_lease_leaves_the_slot_to_the_newer_one`). Verbatim rule text: "A Replaced answer
  (R-26B5T) stops the pass: nothing more is sent, and the slot's stamp stays unknown. What it reports depends on whether
  a lease of the host newer than the one the pass delivered on is live: - With a newer live lease, the pass reports
  nothing, as a pass whose lease ended does: no warning is published and a save does not name the host as failed. That
  lease's own pass sends the slot again, since its stamp is unknown, and reports for the host. If that lease's connect
  hook is cancelled before its pass runs (a Retry, a Suspend, an edit of the host), the slot's stamp stays unknown and
  nothing reports it until the next connection's pass delivers it, as when a pass's own lease ends." Reported as a
  `finding` with `proposed_drop` rather than set aside as a `candidate` because the consequence involves a withdrawn
  credential remaining on a host while a save reports no failure (`could_be_highest: yes`), so the independent drop
  check must judge it.

### Triage notes

Independent drop check `DR-02` returned `DISAGREE`. `g04/f2` proposed dropping under
`crates/farhelm-helm/src/credentials/INTERNALS.md` R-0FYHC, but R-0FYHC is an internal module rule describing current
behavior rather than a product-level exception in `CONTRACT/` waiving R-0GZCQ, R-WTKZZ, R-42X20, and R-GS2BM (R-STXSN).
Recorded in `highest`.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g04/f2` (finding, verified), group `g04-ssh-creds-helm-delivery`, findings log line 2
