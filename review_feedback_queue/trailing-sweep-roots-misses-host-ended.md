# Guarded Delete still refuses a signal-ended tab whose aborted runtime reads unavailable because SessionHosts::sweep_roots misses !tab.host_ended

Reviewed commit: 402b93498b77ea1989223733543d50c1309b0c54

## TLDR

When closing a terminal tab falls back to force-ending its host process and the cleanup sweep afterward fails, the tab
disappears from the UI, yet deleting or replacing the session with safety guards still fails with an error saying that
hidden terminal tab's host cannot be read.

## Details

Bucket: `high`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Guarded Delete still refuses a signal-ended tab whose aborted runtime reads unavailable because SessionHosts::sweep_roots misses !tab.host_ended

Reviewer record `terminal-tabs-menus-streams/f1` (finding, log line 1); location:
`crates/farhelm-supervisor/src/service/session_hosts.rs:844-852`.

Reviewed commit: 402b93498b77ea1989223733543d50c1309b0c54 Suggested bucket: high (borderline other: fail-closed refusal
on a rare signal-ended + failed-after-end-sweep path, though it leaves guarded Delete/Replace broken naming an
already-hidden tab for as long as the post-end sweep retries fail) Confidence: confirmed proposed_drop: none
possible_cover: none TLDR: When closing a terminal tab falls back to force-ending its host process and the cleanup sweep
afterward fails, the tab disappears from the UI, yet deleting or replacing the session with safety guards still fails
with an error saying that hidden terminal tab's host cannot be read. Details: Commit
402b93498b77ea1989223733543d50c1309b0c54 added `HostTab::host_ended` so a tab whose close confirmed its host ended via
verified signal (`end_launch_host` aborts the runtime, leaving `tab.host.liveness()` as `Liveness::Unavailable` or stale
`Running`, while `tab.host.is_placeholder()` remains `false`) is hidden from the tab strip and excluded from Delete's
`SessionHosts::untold()` (`crates/farhelm-supervisor/src/service/session_hosts.rs:985`) and `SessionHosts::live_tabs()`
(`crates/farhelm-supervisor/src/service/session_hosts.rs:1044`) checks per R-FECXS
(`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`). However, after `check_delete_guard` passes
(`crates/farhelm-supervisor/src/service/core.rs:14934-14974`) and returns `GuardedDelete { recheck: true, hosts, .. }`,
`Supervisor::prepare_teardown` sets `let guarded = found.as_ref().is_some_and(|checked| checked.recheck);`
(`crates/farhelm-supervisor/src/service/teardown.rs:379`) and calls `hosts.sweep_roots(guarded)`
(`crates/farhelm-supervisor/src/service/teardown.rs:441-444`). Inside `SessionHosts::sweep_roots`
(`crates/farhelm-supervisor/src/service/session_hosts.rs:837-852`), the recheck loop checks
`if guarded && !tab.host.is_placeholder() && let Liveness::Unavailable { reason, .. } = &status.liveness { anyhow::bail!("terminal tab {}'s host cannot be read ({reason})", tab.tab_id); }`
without checking `!tab.host_ended`. As the commit's own unit test (`session_hosts.rs:1463-1499`) and e2e test
(`crates/farhelm/tests/e2e/host_tabs.rs:1548`) establish, a signal-ended tab whose close aborted the runtime reads
`Liveness::Unavailable` (unattributed) while not being a placeholder. Consequently, guarded Delete (and guarded Replace)
passes `untold()` and `live_tabs()` only to bail immediately in `sweep_roots(true)` with `TeardownError::HostDiscovery`,
directly contradicting R-FECXS and defeating the commit's fix for Delete. Caveat: the unit tests added in commit
402b93498b77ea1989223733543d50c1309b0c54 tested `untold()` and `live_tabs()` directly, and the e2e test ran
`stop_session_guarded` followed by an unconditional `delete_session` after releasing the sweep fault, so none exercised
guarded Delete through `prepare_teardown` -> `sweep_roots(true)`. Verification: call `hosts.sweep_roots(true).await` in
`a_tab_whose_close_confirmed_its_host_ended_is_not_untold_for_delete` (or run a guarded `delete_session` in
`a_signal_ended_tab_whose_last_sweep_fails_is_hidden_and_does_not_hold_stop` before releasing the sweep fault). Fix: add
`&& !tab.host_ended` to the `Liveness::Unavailable` bail guard in `SessionHosts::sweep_roots`
(`crates/farhelm-supervisor/src/service/session_hosts.rs:844-846`), while keeping the `status.pinned_child_root()` check
below it so any surviving pinned child is still swept.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `terminal-tabs-menus-streams/f1` (finding), group `terminal-tabs-menus-streams`, findings log line 1
