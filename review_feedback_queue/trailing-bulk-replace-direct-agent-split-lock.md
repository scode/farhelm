# Bulk Replace split-lock reads can miss a direct agent's replay or uncommitted conversation

Reviewed commit: 88a4e79d570e6a6e6e96253a494921e5f5b9b08a

## TLDR

During a bulk Replace, a directly integrated agent that is still adopting its host after a supervisor restart — or that
reports its conversation just as it exits or errors — can race past the resume check and be replaced and deleted, losing
its resumable conversation.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### TOCTOU split-lock read in check_bulk_replace can miss direct-agent replay or uncommitted conversation

Reviewer record `bulk-replace/f1` (finding, log line 6); location:
`crates/farhelm-supervisor/src/service/core.rs:14284-14299`.

Reviewed commit: 88a4e79d570e6a6e6e96253a494921e5f5b9b08a Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: During a bulk Replace, a direct-agent session that is still adopting its host after a
supervisor restart/reconnect—or that reports its conversation just as it exits or errors—can race past the supervisor's
resume check and be replaced and deleted, losing its resumable conversation. Details: In
`crates/farhelm-supervisor/src/service/core.rs:14284-14299`, `Supervisor::check_bulk_replace` checks direct-agent
readiness in three separate unsynchronized reads:

1. `let run = direct.carried_run();` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1887-1901`) locks
   `shared.state`, extracts `(conversation, replaying)` (returning `(None, false)` whenever `state.core` is `None`), and
   releases the lock (also unnecessarily cloning the entire transcript `Vec`).
2. `let status = direct.status();` (`runtime.rs:1779-1781`) separately borrows the `watch` channel `shared.status`.
3. `super::status::entry_info(entry)` (`core.rs:14299`) reads `direct.status()` and `direct.continues_no_conversation()`
   again.

Concrete trigger routes (established by source analysis):

- Route 1 (host adoption race): A direct-agent session has a durable terminal outcome in SQLite (e.g.
  `LastOutcome::Exited`, recorded before a supervisor restart or before `commit_direct_conversation` persisted the
  host's conversation) and `captured_conversation: None`. After the supervisor restarts, `entry.direct` starts with
  `link = Link::Connecting` and `state.core = None`. While adopting, `service::status::session_status`
  (`crates/farhelm-supervisor/src/service/status.rs:266-275, 315-325`) sees `TerminalEvidence::Unattributed` with
  `recorded.is_terminal() == true`, so the listing already shows `SessionStatus::Exited` and `RestartOffer::NotCaptured`
  (eligible for bulk Replace). When bulk Replace reaches `check_bulk_replace`: (a) `commit_direct_conversation`
  (`core/direct_agents.rs:1607-1610`) sees `status.core == None` and returns; (b) `snapshot.captured_conversation` is
  `None`; (c) `direct.carried_run()` sees `state.core == None` and returns `replaying: false, conversation: None`; (d)
  concurrently, `serve()` (`runtime.rs:2262-2280`) installs `state.core = Some(core)` (with `core.replaying() == true`
  because `info.end > offset`, or with an uncommitted `core.status().conversation == Some(conv)` from the checkpoint,
  and `core.exit.is_some()` or `core.error.is_some()`) and calls `publish_status(shared, true)`, publishing
  `Link::Connected` + `core: Some(core_status)`; (e) `direct.status()` now sees `Link::Connected` + `Some(core_status)`,
  so `direct_agent_running(&status)` is `Some(false)` or `Some(true)` (not `None`), while the stale `run.replaying` is
  `false` and `run.conversation` is `None`; (f) `entry_info(entry)` reads the newly published `Exited`/`Error` status
  with `restart_offer == NotCaptured` and matching `DeleteGuard` (`DeleteGuard::NothingAlive` for `Exited` with no tabs,
  or `guard == None` on the delete step), so `check_bulk_replace` returns `Ok(())` and bulk Replace proceeds to delete
  the original session—destroying the resumable conversation held in the checkpoint or unreplayed tail.
- Route 2 (in-flight update race): On an already-connected runtime, if the direct-agent task processes a conversation
  identity and exit/error (`with_core` + `refresh` -> `publish_status`) between `carried_run()` and `direct.status()` /
  `entry_info()` (for example during `handle_delete_session` where `guard` is `None`), `run.conversation` is stale
  `None` even though `status.core.conversation` is `Some(conv)` and `status.core.exit` is `Some(...)`, so the guard
  passes and destroys the resumable session.

This violates `CONTRACT/session-list.md` (R-T6SEX), `crates/farhelm-proto/CONTRACT.md` (R-M429Y), and
`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (R-K32D7).

How to verify: Inspect `check_bulk_replace` (`core.rs:14284-14318`), `DirectAgentHandle::carried_run`
(`runtime.rs:1887-1901`), `publish_status` (`runtime.rs:2062-2088`), `serve` (`runtime.rs:2262-2280`), and
`session_status` (`service/status.rs:251-330`). A deterministic test can publish `replaying` / `conversation` alongside
`status` or synchronize adoption between the two reads.

Fix: Read the direct agent's `link`, `core` status, `replaying`, and `continues_no_conversation` from one atomic
snapshot (for example by including `replaying` and `continues_no_conversation` in `DirectStatus` published under
`publish_status`, or taking a single lock that guards both `link` and `core`, and feeding that same snapshot into
`entry_info`'s calculation instead of re-reading `direct.status()`). This also avoids cloning the full transcript via
`carried_run()`.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `bulk-replace/f1` (finding), group `bulk-replace`, findings log line 6
