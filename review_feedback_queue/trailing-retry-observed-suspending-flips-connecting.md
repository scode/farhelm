# Retry on an observed-Suspending host transiently publishes Connecting and resets observed_at

Reviewed commit: 587dbc49c334d3eee4a91520745eb7d6169cd742

## TLDR

Clicking Retry on a Tensorlake sandbox that Farhelm observed suspending briefly flips the host from 'Suspending…' to
'Connecting' while checking status, temporarily re-enabling Suspend, Update, Rerun, and session actions (contrary to
`R-Y79SG`), and then overwrites the 'Found suspending at <time>' observation timestamp when Tensorlake still reports
suspending.

## Details

Bucket: `other`. From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Retry on an observed-Suspending host transiently publishes Connecting, re-enabling competing actions and resetting observed_at

Reviewer record `disposable-phase-and-suspending/f2` (finding, log line 2); location:
`crates/farhelm-helm/src/manager.rs:5489-5505,5300-5323`.

Reviewed commit: 587dbc49c334d3eee4a91520745eb7d6169cd742 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: Clicking Retry on a Tensorlake sandbox that Farhelm observed suspending briefly flips the host from 'Suspending…'
to 'Connecting' while checking status, temporarily re-enabling Suspend, Update, Rerun, and session actions (contrary to
R-Y79SG), and then overwrites the 'Found suspending at <time>' observation timestamp when Tensorlake still reports
suspending.

Details:

- In `crates/gui/farhelm-gui/src/hosts/offers.rs:622`, Retry remains enabled while a host is in
  `HostStateView::EnvironmentChanging { direction: Suspending, requested_at: None, observed_at: Some(t1), starting: false }`
  (an externally initiated suspension).
- When the user clicks Retry, `manager.retry_now(host)` nudges the actor with `fresh_window = true`, so `HostActor::run`
  calls `connect_phase(..., active = true, ...)` (`crates/farhelm-helm/src/manager.rs:4988-4996`).
- In `connect_phase` (`crates/farhelm-helm/src/manager.rs:5489-5511`), only
  `HostState::Suspended { suspended_by_farhelm_at: Some(_), .. }` suppresses publishing `HostState::Connecting` during
  `attempt == 0`'s pre-dial provider status check. For `HostState::EnvironmentChanging { observed_at: Some(t1), .. }`,
  `confirmed_suspend` is `false`, so line 5498 immediately overwrites the published state with
  `HostState::Connecting { attempt: 0, .. }` before calling `provider.status(&binding)` (bounded at 10s).
- This causes two defects:
  1. While the provider status check is in flight, `HostState::Connecting` clears `lifecycle_changing(&host.state)` in
     the GUI and clears `ProvisioningService::lifecycle_refusal`
     (`crates/farhelm-helm/src/provisioning/service.rs:3619`) in the helm, briefly re-enabling competing lifecycle and
     provisioning actions (Suspend, Update, Rerun, session actions) on a still-suspending sandbox (violating `R-Y79SG`).
  2. When `provider.status(&binding)` returns `Ok(EnvironmentStatus::Suspending)` again, `AttemptOutcome::Suspending`
     (`crates/farhelm-helm/src/manager.rs:5300-5323`) computes `previous` from `self.status.borrow().state`. Because
     `connect_phase` replaced that state with `HostState::Connecting`, `previous` is `None`, so `observed_at` is
     replaced with a fresh `unix_millis()` (losing the original first-sight timestamp `t1`) and
     `release_shared_connections` runs again (unlike `OwnedElsewhere`, which preserves the first observation time across
     Retries).
- Verification: Source analysis of `crates/farhelm-helm/src/manager.rs:4988-4996,5300-5323,5489-5511,5935-5960`,
  `crates/farhelm-helm/src/provisioning/service.rs:3619`, and `crates/gui/farhelm-gui/src/hosts/offers.rs:622` (no
  runtime reproduction executed).
- Fix: Extend the pre-dial quiet-state preservation in `connect_phase` (lines 5489-5497) and `attempt` (lines 5935-5960)
  to also preserve `HostState::EnvironmentChanging { observed_at: Some(_), .. }` through `attempt == 0`'s provider
  status check, publishing `HostState::Connecting` only if `environment_gate` decides `EnvironmentGate::Dial { .. }`.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `disposable-phase-and-suspending/f2` (finding), group `disposable-phase-and-suspending`, findings log line 2
