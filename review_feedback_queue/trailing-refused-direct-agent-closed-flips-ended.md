# Closing a refused-for-good direct-agent runtime briefly publishes agent_ended: true

Reviewed commit: af0c42880c254c3fcdebf10bbf2b1c2b64d6ff95

## TLDR

When a direct-agent runtime has permanently refused its host after witnessing an earlier exit, closing that runtime
during Delete teardown or supervisor shutdown briefly reports the agent as definitively ended (`agent_ended: true`),
which can let a concurrent host Uninstall proceed while the refused host may still be running (borderline
`highest`/`high`/`other`).

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Independent drop check (`DR6`): `DISAGREE` on dropping under unlanded `plans/queue/direct-agent-runtime-stability.md`
PR 05. PR 05 does not cover `DirectStatus::agent_running()`, `agent_ended`, `Link::Closed`, or `close_if`, and its
binding completion criteria do not require clearing `status.core` on `Ended::Unusable`.

### DirectStatus::agent_running flips from None to Some(false) when a refused-for-good runtime transitions to Link::Closed, publishing agent_ended: true

Reviewer record `acp-failed-and-flags/f2` (finding, log line 5); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1931`.

Reviewed commit: af0c42880c254c3fcdebf10bbf2b1c2b64d6ff95 Suggested bucket: highest (narrow race window, but established
route: closing a runtime that refused its host for good after a witnessed exit publishes `agent_ended: true` on
`ListSessions` and hints connected helms during Delete's up-to-60s `agent_hosts.end` window or supervisor shutdown
`close_direct_agents`, letting a concurrent `plan_uninstall` clear a host whose refused agent host may still be running
another process, or letting `close_if` on an already-closed runtime treat it as known-ended; if this race window is
judged too narrow or non-consequential because Delete/shutdown is already underway, this would move to `high` or
`other`) Confidence: confirmed proposed_drop: none possible_cover: none Caveats: Triggering the `agent_ended: true` leak
requires a direct-agent session whose runtime witnessed `core.exit` and subsequently transitioned to
`Link::Unavailable { stopped: Some(_), .. }` (host refused for good), followed by `DirectAgentHandle::close()` (which
happens in `teardown.rs:653` before `agent_hosts.end` waits up to 60s, or in `direct_agents.rs:2443` during
`close_direct_agents`) while a `ListSessions` read occurs before teardown finishes or reopens the runtime. TLDR: When a
failed Antigravity (ACP) session's agent host was refused by the supervisor after an earlier exit (so the supervisor
must treat the agent as possibly still running), closing that runtime during teardown or shutdown causes the supervisor
to briefly report the agent as definitively ended (`agent_ended: true`) and push a refresh hint to the helm. During that
window, host Uninstall can see the session as ended and proceed while the refused host may still be running. Details: In
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1928-1938`, `DirectStatus::agent_running` matches
`(_, Some(core)) if core.exit.is_some() && self.stopped_for_good().is_none() => Some(false)` before matching
`Link::Closed => None` (line 1935). `stopped_for_good()` (`runtime.rs:1946-1959`) returns `Some(...)` only for
`Link::Unavailable { stopped: Some(_), .. }` and returns `None` for `Link::Closed`. When a runtime enters
`Ended::Unusable` (`runtime.rs:2686-2703`) after having previously witnessed `core.exit` (preserving
`self.core = Some(core)`), `self.link` is `Link::Unavailable { stopped: Some(_), .. }` and `agent_running()` properly
returns `None` (honoring `R-N0Z5E` and `R-CF6Z6`: "once the runtime refused the host for good, even after an exit it
witnessed"). However, when `DirectAgentHandle::close()` is called — for example in
`crates/farhelm-supervisor/src/service/teardown.rs:653` before the up-to-60s `agent_hosts.end(...)` call, or in
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2443` (`close_direct_agents`) —
`wait_closed(&shared).await` returns (`runtime.rs:2700`) and calls `set_link(&shared, Link::Closed)` (`runtime.rs:2701`)
without clearing `self.core`. Immediately: (1) `agent_running()` matches arm 2 (`Link::Closed` + `core.exit.is_some()` +
`stopped_for_good().is_none()`) and flips from `None` to `Some(false)`; (2) `listed_status`
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1147`, added in this commit) detects the `agent_running()`
change and hints connected helms; (3) `error_agent_ended` (`crates/farhelm-supervisor/src/service/status.rs:354`) and
`DirectStatus::session_status` (`runtime.rs:1969`) both report `agent_ended: true` on `ListSessions` while
`agent_hosts.end` is still running (or before shutdown completes), violating `R-CF6Z6` and `R-N0Z5E`; and (4) `close_if`
(`runtime.rs:2418-2432`), which synthesizes `Link::Closed` when `state.closed` is true, also hands
`agent_running() == Some(false)` to `restart_may_close` (`direct_agents.rs:855`) instead of `None`. Verification:
construct `DirectStatus { link: Link::Closed, core: Some(core_with_exit) }` in a unit test and observe
`status.agent_running() == Some(false)` instead of `None`. Fix: match `Link::Closed` explicitly to `None` before the
`core.exit.is_some()` arm (e.g., `(Link::Closed, _) | (Link::Unavailable { stopped: Some(_), .. }, _) => None`, and
explicitly match
`(Link::Connected | Link::Connecting | Link::Unavailable { stopped: None, .. }, Some(core)) if core.exit.is_some() => Some(false)`).

### Corroborating record: close_if on Link::Closed when core.exit.is_some() amplifies acp-failed-and-flags/f2 during orderly stop

Reviewer record `agent-run-reap/c5` (candidate, log line 10); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1928-1938`.

Revision (Turn 3 cross-group synthesis with acp-failed-and-flags/f2): Reason: proposed_drop / covered by sibling group
finding acp-failed-and-flags/f2 (do not duplicate). Re-evaluated close_if (runtime.rs:2412-2438) against
acp-failed-and-flags/f2 (DirectStatus::agent_running returning Some(false) on Link::Closed when core.exit.is_some()).
Because close_if synthesizes Link::Closed whenever state.closed is true (lines 2418-2422), if an orderly supervisor stop
(close_direct_agents) sets state.closed while Restart awaits settle_earlier_agent_hosts on an exited runtime — including
one whose shared.status.link had transitioned to Link::Unavailable { stopped: Some(..), .. } — close_if masks
stopped_for_good() with Link::Closed, agent_running() returns Some(false) instead of None, and restart_may_close returns
true instead of refusing at close_if. Restart then runs sweep_before_direct_restart and end_earlier_agent_hosts before
spawn_direct_agent_in_host fails at self.starting_launch() (LaunchesClosed) and reopen_previous_runtime skips reopen
(!hosts_stopping()). This violates R-BB0YW/R-HADPJ ('sweeping nothing' when close_if should refuse a closed or
permanently unusable runtime), but the root defect is already reported in acp-failed-and-flags/f2 (fixing
DirectStatus::agent_running() to return None for Link::Closed fixes both). All other Link variants and non-orderly-stop
paths in close_if remain refuted. could_be_highest: no (requires an orderly supervisor stop racing Restart on an
already-exited agent, and root defect is already filed as acp-failed-and-flags/f2).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-failed-and-flags/f2` (finding), group `acp-failed-and-flags`, findings log line 5
- `agent-run-reap/c5` (candidate, duplicate), group `agent-run-reap`, findings log line 10
