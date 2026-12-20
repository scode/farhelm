# Agent-host death discards uncommitted `/model` and `/effort` choices before Restart or ticker can save them

Reviewed commit: c77664795b41713cfa1330ec1cb291cb939397f0

## TLDR

If an Antigravity (ACP) agent's host process dies shortly after you change model or effort with `/model` or `/effort` —
before the supervisor's periodic ticker writes that choice to disk, or after a transient database write failure — the
supervisor drops the choice from memory when the host disappears. Plain Restart still succeeds on that session, but
silently reverts to the original launch model and effort (or an older saved choice) instead of keeping your switch.

## Details

Bucket: `high` (borderline `high`/`other`; elevated from the reviewer's suggested `other` under unattended trailing
review rules because restarting onto an unintended or costlier model after a host crash can materially degrade UX, while
triage may lower it to `other` if re-selecting the setting is minor; not `highest` because no user-owned work, data,
credentials, or processes are lost). From the trailing review of
`0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `drop_core_and_viewers` clears `state.core` without preserving settled `DirectConfigOverrides`

Reviewer record `acp-restart-runtime-and-hosts/f1` (finding, log line 1); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2805` (and `3476-3489`).

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `c77664795b41713cfa1330ec1cb291cb939397f0`,
  `#5754`)
- Suggested bucket: `other` (borderline `high`; recorded as `high` for unattended bucket-uncertainty surfacing)
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none (related to `trailing-drop-core-discards-stderr-tail.md`, which concerns `stderr_tail` on
  never-started launch errors rather than `DirectConfigOverrides` across Restart)

In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:2805-2810`, `DirectAgentHandle::settled_config_overrides`
reads exclusively from `state.core.as_ref()?`:

```rust
pub(crate) fn settled_config_overrides(&self) -> Option<DirectConfigOverrides> {
    let state = self.shared.state.lock().expect("direct agent state lock");
    let core = state.core.as_ref()?;
    core.settled_config_overrides()
        .or_else(|| core.before_clear.clone())
}
```

When the agent host goes away (`Ended::Gone` at `runtime.rs:3394-3406`, or `Ended::Unusable` at `runtime.rs:3429`), the
runtime calls `drop_core_and_viewers(&shared)` (`runtime.rs:3476-3489`), which sets `state.core = None`. Unlike the
other fields preserved for subsequent ticker commits and Restart of a gone host — `status.core.conversation` (kept in
`DirectStatus::core`), `state.continues_none`, and `state.dropped_queue` — `drop_core_and_viewers` does not retain the
core's last settled `DirectConfigOverrides`.

If a user accepts `/model` or `/effort` and the host dies before the next `direct_agents_pass` tick
(`crates/farhelm-supervisor/src/service/ticker.rs:1248`) commits it (or while a prior tick write failed),
`DirectAgentHandle::settled_config_overrides()` immediately returns `None`. Both the next ticker pass and a subsequent
plain Restart (`crates/farhelm-supervisor/src/service/core.rs:13277` -> `commit_direct_config_overrides` at
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2991`) see `None` and skip saving the choice, even though
the supervisor stayed up, received the accepted reply, and allows plain Restart of the gone host (`R-QHC43`, `R-K32D7`,
`R-BQ832`). `R-K32D7` only accepts losing the newest choice on an OS crash or power loss (`R-0DVA3`, `R-GC9N8`), not on
host disappearance while the supervisor remains running. The same gap holds during mid-`/clear` host death
(`Phase::Clearing` or `opening_unsaved()`), where `core.before_clear` holds the prior settled pair.

How to verify: in `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs` (or
`direct_agent/runtime/tests.rs`), accept a `/model` switch on a running direct session with no ticker (so SQLite still
holds `NULL`), end/remove the agent host so the runtime transitions to `Link::Gone` and runs `drop_core_and_viewers`,
then assert `runtime.settled_config_overrides()` or run plain `restart_session` and check
`saved_direct_config_for_test`.

Fix: preserve the dropped core's settled pair on `SharedState` inside `drop_core_and_viewers` (e.g.
`dropped_config_overrides: Option<DirectConfigOverrides>` initialized from
`core.settled_config_overrides().or_else(|| core.before_clear.clone())` so mid-`/clear` deaths also preserve
`before_clear` rather than an unsaved fallback), and return `state.dropped_config_overrides.clone()` when `state.core`
is `None` in `DirectAgentHandle::settled_config_overrides()`.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-restart-runtime-and-hosts/f1` (finding), group `acp-restart-runtime-and-hosts`, findings log line 1
