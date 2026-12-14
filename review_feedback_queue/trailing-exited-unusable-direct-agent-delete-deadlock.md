# Exited direct-agent session with Stopped::NewerCheckpoint/Unusable deadlocks Delete and bypasses Uninstall

Reviewed commit: af0c42880c254c3fcdebf10bbf2b1c2b64d6ff95

## TLDR

If a direct agent exits and its host later becomes permanently unreadable (corrupt or newer-version checkpoint), the
session stays listed as Exited, causing Delete from the app to fail forever with "try again", single Replace to strand
two sessions, and host Uninstall to treat the session as ended (borderline `highest`/`high`).

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Exited direct-agent session with Stopped::NewerCheckpoint or Stopped::Unusable deadlocks GUI Delete at core.rs:14724 with a false retry message and bypasses Uninstall's running-session check

Reviewer record `acp-failed-and-flags/f5` (finding, log line 12); location:
`crates/farhelm-supervisor/src/service/core.rs:14724`.

Revision note: tightened consequence (b) after checking `check_bulk_replace` (`core.rs:14505`) — bulk Restart/Replace is
refused before creation by `status.agent_running().is_none()` (still with a generic retry message), whereas single GUI
Replace and Replace with do create the replacement session first and then fail on source Delete at `core.rs:14724`,
stranding two sessions. Reviewed commit: af0c42880c254c3fcdebf10bbf2b1c2b64d6ff95 Suggested bucket: highest (the Delete
deadlock + false "cannot be read right now ... try again" refusal + single Replace stranding two sessions is solidly
`high`; elevated to `highest` because `SessionStatus::Exited` also makes `SessionInfo::agent_known_ended()` return
`true` while `DirectStatus::agent_running()` is `None` on a permanently refused host that `R-1PMHJ`/`R-N0Z5E` say may
run another agent, letting host Uninstall proceed via `require_no_running_sessions` — if that Uninstall bypass is judged
not to cross the user-work loss boundary, this moves to `high`) Confidence: confirmed proposed_drop: none
possible_cover: none Caveats: The `core.rs:14724-14733` refusal arm itself was split out in `14a00df2` (#5355) and
touched in `af0c4288` (`direct_agent_running(&status)` -> `status.agent_running()`). In `af0c4288`, `Error` rows were
unified with `DirectStatus::agent_running()` via `agent_ended` (so `Stopped::*` flips `agent_ended` to `false`), whereas
`Exited` rows in `status.rs` still bypass `agent_running()` and `core.rs:14724` still returns a transient "try again"
string for a permanent refusal (`Stopped::NewerCheckpoint` / `Stopped::Unusable`). Also applies briefly to an in-flight
`AgentEnded`/`NothingAlive` Delete of an `Error` row whose runtime enters `Stopped::NewerCheckpoint`/`Stopped::Unusable`
before arrival, though an `Error` row's next listing updates `agent_ended` to `false` whereas an `Exited` row stays
`Exited` permanently. TLDR: If a directly integrated agent exits and its host later becomes unreadable for good (a
corrupt checkpoint or one written by a newer Farhelm), the session keeps showing Exited even though the supervisor
refuses to trust that exit. Clicking Delete in the desktop app then fails forever with "cannot be read right now ...
Check the session and try again" — even when Stop and Restart explicitly tell you to delete the session — single Replace
strands two sessions, and host Uninstall treats the session as ended. Details: In
`crates/farhelm-supervisor/src/service/core.rs:14697-14735` (`still_alive_for_delete`, updated in `af0c4288` to call
`status.agent_running()`), when `require_ended` is true (`DeleteGuard::AgentEnded` or `DeleteGuard::NothingAlive`) and
`entry.direct` has entered `Link::Unavailable { stopped: Some(Stopped::NewerCheckpoint | Stopped::Unusable), .. }`: (1)
`undeletable_direct_host` (`direct_agents.rs:651-660`) returns `None` because both causes have
`delete_ends_host() == true`; (2) `status.agent_running()` (`runtime.rs:1928-1938`) returns `None` because
`stopped_for_good().is_some()` (per `R-1PMHJ`: "After a permanent refusal the exit says nothing about the host now
answering... the exit cannot satisfy Delete's ended-agent guard"); (3) `direct_runtime_retrying(&status)` is `false`;
and (4) execution falls into `core.rs:14724-14733`, which returns
`Ok((Some("this session's agent host cannot be read right now, so its agent may still be running"), None))`.
`handlers.rs:1338-1343` wraps that into `"... so nothing was deleted. Check the session and try again."` — violating
`R-0GZCQ` because the runtime stopped trying for good and retrying can never succeed. Worse, in
`crates/farhelm-supervisor/src/service/status.rs:147-166` (`direct_evidence` returns `Owned { dead: true }` when
`core.exit.is_some()` before checking `status.link`) and `status.rs:268-327` (when `direct_evidence` returns
`Unattributed` on reload with durable `LastOutcome::Exited`, line 276 maps `Unattributed` to `None` and line 311 still
returns `SessionStatus::Exited`), `ListSessions` keeps listing the session as `Exited` rather than `Unknown`. Because
the desktop app always draws `DeleteGuard::NothingAlive`/`AgentEnded` (never `Unconditional`) for an `Exited` row: (a)
the session is permanently undeletable from the desktop app, contradicting `stopped_direct_refusal`
(`direct_agents.rs:622-635`), which instructs the user to delete the session (and only adds a caveat for `Error` rows),
and `core.rs:14694-14696` ("Delete is also the recovery path for a direct agent whose checkpoint we can't read"); (b)
single GUI Replace and Replace with (`crates/farhelm-helm/src/sessions.rs:4992-4996`) do not run `check_bulk_replace`,
so they create the replacement session first and then fail on source Delete at `core.rs:14724`, stranding two sessions
(bulk Restart/Replace is refused before creation at `core.rs:14505`, though still with a generic retry message); and (c)
`SessionInfo::agent_known_ended()` (`crates/farhelm-proto/src/lib.rs:1595`) returns `true` for `Exited`, so
`require_no_running_sessions` (`crates/farhelm-helm/src/provisioning/service.rs:4105`) clears host Uninstall even though
`agent_running()` is `None` (`R-K8PV2`/`R-1PMHJ`). Verification: construct an `Exited` direct-agent `SessionEntry` whose
`DirectStatus` has `Link::Unavailable { stopped: Some(Stopped::NewerCheckpoint), .. }` (with or without `core.exit`),
observe `entry_info(&entry).status` is `SessionStatus::Exited` (`agent_known_ended() == true`),
`DeleteGuard::for_session` is `NothingAlive`, and `still_alive_for_delete(&entry, DeleteGuard::NothingAlive)` returns
the "cannot be read right now" refusal. Fix: (1) when `entry.direct` has `stopped_for_good().is_some()`,
`session_status` should not report `SessionStatus::Exited` as if the agent were known ended (report `Unknown` so
Uninstall refuses and Delete/Replace ask for consent and send `DeleteGuard::Unconditional`, matching `core.rs:14694` and
`R-1PMHJ`); and (2) in `core.rs:14724-14733`, format a permanent refusal via `stopped_direct_refusal` (or an actionable
refusal naming the cause rather than "cannot be read right now ... try again") when `status.stopped_for_good()` is
`Some`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-failed-and-flags/f5` (finding), group `acp-failed-and-flags`, findings log line 12
