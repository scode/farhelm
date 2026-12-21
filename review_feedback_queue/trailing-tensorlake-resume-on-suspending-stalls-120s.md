# Tensorlake Resume does not reject a Suspending sandbox, swallowing Conflict and stalling 120s

Reviewed commit: 587dbc49c334d3eee4a91520745eb7d6169cd742

## TLDR

If you click Resume (or a launcher wake runs) while a Tensorlake sandbox is already suspending, the helm does not reject
the Resume; instead it replaces the observed suspending state with 'Resuming…', ignores Tensorlake's 409 Conflict, and
polls the now-suspended sandbox for two full minutes while holding the host lock before timing out.

## Details

Bucket: `high` (borderline `high`/`other`; elevated from the reviewer's suggested `other` under unattended
bucket-uncertainty surfacing because external or idle-timeout suspension racing Resume or launcher wake locks the host
for two minutes and blocks Suspend, Delete, Update, and Retry; triage may lower to `other` if the race is rare). From
the trailing review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tensorlake Resume does not reject a Suspending sandbox, swallowing Conflict and stalling 120s

Reviewer record `disposable-phase-and-suspending/f1` (finding, log line 1); location:
`crates/farhelm-helm/src/tensorlake/lifecycle.rs:290-346`.

Reviewed commit: 587dbc49c334d3eee4a91520745eb7d6169cd742 Suggested bucket: other (could be high if
external/idle-timeout suspension races with Resume or launcher wake frequently) Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: If a user clicks Resume (or a launcher wake runs) while a Tensorlake sandbox is already suspending, the helm does
not reject the Resume; instead it replaces the observed suspending state with 'Resuming…', ignores Tensorlake's 409
Conflict, and polls the now-suspended sandbox for two full minutes while holding the host lock before timing out.

Details:

- In commit 587dbc49c334d3eee4a91520745eb7d6169cd742, `SandboxStatus::Suspending` was separated from
  `SandboxStatus::Suspended` across status checks (`crates/farhelm-helm/src/tensorlake/hosts.rs:92`) and sandbox
  creation (`crates/farhelm-helm/src/tensorlake/hosts.rs:504-505`), and the GUI withholds Resume when it has already
  observed `EnvironmentChanging { direction: Suspending, .. }` or `OwnedElsewhere { suspending_observed_at: Some(_) }`
  (`R-Y79SG`, `R-EGQGR`).
- However, `crates/farhelm-helm/src/tensorlake/lifecycle.rs` (`change_tensorlake` at lines 177-245 and `transition` at
  lines 290-346) was not updated to guard against an observed or provider-reported `Suspending` state:
  1. Because an externally observed suspension is held only in the actor's `HostState` and does not hold the host
     provisioning lock, `provision_lock_or_busy` (line 183) succeeds immediately when a Resume races an external
     suspension (or arrives from a frame drawn before the push).
  2. `environment::lifecycle::perform` (`crates/farhelm-helm/src/environment/lifecycle.rs:96`) calls
     `manager.hold_connection(host, EnvironmentChanging { direction: Resuming, requested_at: Some(now_ms()), .. })`,
     immediately overwriting the observed `Suspending` (or `OwnedElsewhere { suspending_observed_at: Some(_) }`) state
     with a Farhelm-attributed `Resuming…` spinner.
  3. In `transition` (lines 290-346), `api.get_sandbox` returns `initial.status == SandboxStatus::Suspending`. Because
     `initial.status != SandboxStatus::Running`, line 321 calls `api.resume_sandbox(key, sandbox)`. When Tensorlake
     rejects resuming a suspending sandbox with `409 Conflict`, line 326
     (`Ok(()) | Err(TensorlakeError::Conflict { .. }) => {}`) treats the conflict as 'already transitioning to target'
     and enters the 120-second poll loop (lines 330-345).
  4. The poll loop only terminates early on `SandboxStatus::Running`, `Terminated`, or `ResumeFailed`. Once the sandbox
     finishes suspending into `SandboxStatus::Suspended`, the loop continues polling once per second for the remainder
     of the 120-second deadline, holding the host provisioning lock (blocking Suspend, Delete, Update, Retry) until it
     finally fails with 'Tensorlake did not finish resuming this host within 120 seconds; try again'.
- Verification: Source analysis of `crates/farhelm-helm/src/tensorlake/lifecycle.rs:177-346` and
  `crates/farhelm-helm/src/environment/lifecycle.rs:77-125` (no runtime reproduction executed).
- Fix: In `transition()`, when `resume` is true and `initial.status == SandboxStatus::Suspending`, refuse immediately
  with `ErrorKind::Conflict` (matching the wording in `tensorlake/hosts.rs:505`: wait for suspension to finish before
  resuming) without calling `resume_sandbox` or entering the 120s poll loop; optionally also check
  `manager.status(host)` before taking the hold if the actor already recorded an observed suspension, or fail fast in
  the poll loop if `resume_sandbox` returned `Conflict` and `get_sandbox` still reports `Suspending`/`Suspended`.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `disposable-phase-and-suspending/f1` (finding), group `disposable-phase-and-suspending`, findings log line 1
