# OwnedElsewhere with observed suspension shows a spurious disabled inline Resume button in Hosts

Reviewed commit: 587dbc49c334d3eee4a91520745eb7d6169cd742

## TLDR

When Retry discovers that a Tensorlake sandbox managed by another Farhelm is suspending, the Hosts row unexpectedly
shows a greyed-out inline Resume button whose tooltip says 'Resume this sandbox and continue its sessions', and once
suspension finishes and Retry checks again, the inline button disappears and the menu flips back to an enabled Suspend
option.

## Details

Bucket: `other`. From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### OwnedElsewhere with observed suspension shows a spurious disabled inline Resume button in Hosts and flips back to enabled Suspend once Suspended

Reviewer record `disposable-phase-and-suspending/f3` (finding, log line 3); location:
`crates/gui/farhelm-gui/src/hosts/offers.rs:435-439`.

Reviewed commit: 587dbc49c334d3eee4a91520745eb7d6169cd742 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: When Retry discovers that a Tensorlake sandbox managed by another Farhelm is suspending, the Hosts row
unexpectedly sprouts a greyed-out inline Resume button whose tooltip says 'Resume this sandbox and continue its
sessions', and once suspension finishes and Retry checks again, the inline button disappears and the menu flips back to
an enabled Suspend option.

Details:

- In `crates/gui/farhelm-gui/src/hosts/offers.rs:435-439`, `lifecycle_of` was changed to:
  `state if lifecycle_changing(state) || resumable(state) => Some(Lifecycle::Resume)`
- Because `lifecycle_changing` (`crates/gui/farhelm-gui/src/hosts/offers.rs:411-415`) now returns `true` for
  `HostStateView::OwnedElsewhere { suspending_observed_at: Some(_), .. }`, `offers()` (`offers.rs:624`) returns
  `lifecycle: Some((Lifecycle::Resume, false))`.
- `crates/gui/farhelm-gui/src/hosts.rs:981` and `crates/gui/farhelm-gui/src/hosts/lifecycle.rs:94-110` render an inline
  `Resume` button whenever `offered` is `Some((Lifecycle::Resume, _))` (even when disabled), with hover help
  `ui.resume_help(false)` ('Resume this sandbox and continue its sessions') rather than a reason explaining that the
  sandbox is suspending.
- Unlike `EnvironmentChanging` (which settles into `Suspended` where Resume becomes enabled), an `OwnedElsewhere` row
  stays `OwnedElsewhere` when suspension completes (`suspending_observed_at` clears to `None` in
  `crates/farhelm-helm/src/manager.rs:6019-6026`). At that point `lifecycle_changing` and `resumable` are both `false`,
  so the inline `Resume` button vanishes and `lifecycle_of` flips back to enabled `Some(Lifecycle::Suspend)` on a
  confirmed-suspended sandbox.
- Verification: Source analysis of `crates/gui/farhelm-gui/src/hosts/offers.rs:404-441,566-625`,
  `crates/gui/farhelm-gui/src/hosts/lifecycle.rs:76-112`, `crates/gui/farhelm-gui/src/hosts.rs:976-988`, and
  `crates/farhelm-helm/src/manager.rs:6019-6026` (no runtime reproduction executed).
- Fix: In `offers::lifecycle_of`, treat `HostStateView::OwnedElsewhere { suspending_observed_at: Some(_), .. }` as
  `None` (or keep `Some(Lifecycle::Suspend)` disabled in the menu without showing an inline `Resume` button), so an
  ownership-refused row does not show a spurious disabled inline Resume button with resume tooltip while suspending.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `disposable-phase-and-suspending/f3` (finding), group `disposable-phase-and-suspending`, findings log line 3
