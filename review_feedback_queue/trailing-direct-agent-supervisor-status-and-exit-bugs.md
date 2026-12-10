# Supervisor direct-agent reporting has five status, exit-code, throttling, and replay bugs

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

Five status and reporting mismatches for directly integrated agent sessions in the supervisor: replaying a keyed Create
always reports `terminal_missing: true`; live direct-agent sessions are treated as ended by activity-flush throttling;
wrapper failures omit stderr excerpts and mask the runtime's excerpted error; sentinel errors omit the agent-host socket
address; and `stop_live_agent` discards the direct agent's observed exit code.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### replay_created_session checks only entry.terminal, always returning terminal_missing: true for replayed direct-agent creates

Reviewer record `g15/f11` (finding); location: crates/farhelm-supervisor/src/service/core.rs:10799-10811 (commit
e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: When a keyed create of a directly integrated agent is replayed (for example after a retry or network blip),
the returned session metadata wrongly sets `terminal_missing: true` even though the direct agent is running normally.
**Details**: In `crates/farhelm-supervisor/src/service/core.rs:10799-10811` (`replay_created_session`),
`terminal_missing` is computed from the live session map using only `entry.terminal`:

```rust
let terminal_missing = {
    let sessions = self.sessions.lock().await;
    sessions.get(&row.id).map_or_else(
        || { /* restarting_rows */ },
        |entry| super::status::agent_terminal_missing(entry.terminal.as_ref()),
    )
};
```

Directly integrated agents never populate `entry.terminal` (`entry.terminal` is always `None`; their runtime is stored
in `entry.direct`). Consequently, `super::status::agent_terminal_missing(entry.terminal.as_ref())` unconditionally
returns `true` for every live direct-agent session on a keyed create replay, contradicting
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-KS6WW` and `service/core/CONTRACT.md` `R-NMG3V` (and
disagreeing with the first create reply at `core.rs:12446-12449`, which checks `entry.direct` first).

Fix: Use the shared entry-level helper (matching `core.rs:12446-12449` and `service/status.rs`): check
`entry.direct.as_ref().map(|direct| direct.status().host_missing())` before falling back to
`super::status::agent_terminal_missing(entry.terminal.as_ref())`. **possible_cover**: none **proposed_drop**: none

### publish_held_for_ended treats live direct-agent sessions as ended, bypassing fleet-wide activity flush throttling

Reviewer record `g17/f1` (finding); location: crates/farhelm-supervisor/src/service/ticker.rs:1097 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Active directly integrated agent sessions publish their held last-activity timestamps individually on the next
ticker cycle instead of waiting for the once-per-minute fleet-wide flush, reintroducing extra supervisor change hints
and helm refreshes per busy session. **Details**: In `crates/farhelm-supervisor/src/service/ticker.rs:1085-1108`,
`publish_held_for_ended` decides whether a session has ended by inspecting only `entry.terminal`:

```rust
let ended = !matches!(
    entry.terminal.as_ref().map(|host| host.evidence()),
    Some(
        crate::hosts::HostEvidence::Owned { dead: false, .. }
            | crate::hosts::HostEvidence::Unattributed
    )
);
```

For every directly integrated agent session, `entry.terminal` is `None` (its host lives in `entry.direct`). Consequently
`ended` evaluates to `true` even while the agent is live and working or while its host is `Unattributed`
(connecting/unreadable).

Concrete failure route:

1. On tick N, `tick()` (`ticker.rs:1157-1158`) runs `sample_pass` and then `direct_agents_pass` (`ticker.rs:1182-1226`),
   which calls `activity_to_hold` and stores the advance into `entry.session.held_activity_at` (intending for
   `flush_held_activity` to batch-publish it once per `activity_quantum`).
2. On tick N+1 (2 seconds later), `sample_terminals` (`ticker.rs:1489`) calls
   `publish_held_for_ended(sup, &entries, stop)`. Because `entry.terminal` is `None`, it treats every direct agent as
   ended and immediately calls `publish_held_activity`, performing a SQLite write and calling
   `sup.hint_sessions_changed()` per session instead of waiting for `flush_held_activity`.

Contracts violated: `crates/farhelm-supervisor/src/service/status/INTERNALS.md`, R-3YG7J (steady working drift must be
held and published together in one flush per quantum with one hint; immediate publish is only for a sample that already
hints or a session that has ended) and R-R1Z4Y (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`: "which the
ticker holds and publishes by the same quantum rule as a sampled screen's").

Fix: Use `super::status::entry_evidence(entry)` (making it `pub(super)`) in `publish_held_for_ended`, treating
`TerminalEvidence::Owned(OwnedTerminal { dead: false, .. }) | TerminalEvidence::Unattributed` as not ended. Because
`direct_agents_pass` currently relies accidentally on `publish_held_for_ended` to publish promptly when a direct agent
finishes a turn or starts waiting, also call `publish_held_activity` inside `direct_agents_pass` when
`direct_work_starts` is true or when `sample.direct_state` transitions (e.g., Working -> Idle or Working -> Waiting),
preserving R-88N50 (idle, waiting, and ended rows are not delayed). Verify with a unit test in `ticker.rs` confirming a
continuously working direct agent holds its activity across ticks until `flush_held_activity` runs, while one that
transitions to Idle/Waiting or exits publishes promptly. **possible_cover**: none **proposed_drop**: none

### observe_entry's wrapper-failure path omits the stderr excerpt for direct agents and permanently masks the runtime's excerpted error

Reviewer record `g17/f4` (finding); location: crates/farhelm-supervisor/src/service/status.rs:795 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: When a directly integrated agent fails before starting (for example, a login shell or wrapper failure), the
session's error message drops the agent's stderr excerpt instead of quoting it, hiding the cause from the user.
**Details**: When a directly integrated agent's wrapper or login shell exits before the launch shim consumes its spec,
`observe_entry` (`crates/farhelm-supervisor/src/service/status.rs:785-801`) sees
`entry_evidence(entry) == TerminalEvidence::Owned(OwnedTerminal { dead: true, .. })`, obtains the generic
wrapper-failure diagnosis from `wrapper_failure_detail`, and calls `append_launch_excerpt(entry, detail)`
(`status.rs:795`).

However, `append_launch_excerpt` (`crates/farhelm-supervisor/src/service/launch_artifacts.rs:59-77`) only checks
`entry.terminal`:

```rust
let Some(host) = entry.terminal.as_ref() else {
    return detail;
};
```

Because `entry.terminal` is `None` for every direct agent, `append_launch_excerpt` returns `detail` unchanged with no
stderr excerpt. `observe_entry` then commits that excerpt-free `detail` as `LastOutcome::Error { detail }`
(`status.rs:818-825`). Once committed, `session_status` (`status.rs:248-255`) gives `LastOutcome::Error` precedence over
`direct.status().core.error` (which did carry the stderr excerpt under R-8SQ2T), permanently masking the stderr lines
from listings.

The same omission occurs on already-dead `StopSession` in `crates/farhelm-supervisor/src/service/handlers.rs:1080-1115`,
which also checks only `entry.terminal` (`probe == TerminalProbe::Dead` is false and `exit_code` is `None` for direct
agents, bypassing `wrapper_failure_detail` and losing the exit code from `entry.direct`).

Contract violated: `crates/farhelm-supervisor/src/service/status/CONTRACT.md` R-NB4RF (updated in this commit: "The
excerpt quotes only this launch's host's visible screen (a directly integrated agent's stderr), and only after the
host's exit record has been processed").

Fix: Expose the runtime's bounded stderr excerpt (from `DirectAgentRuntime` once `core.exit.is_some()`) on
`DirectAgentHandle` / `CoreStatus` and have `append_launch_excerpt` quote it for `entry.direct` when
`core.exit.is_some()` (mirroring `HostEvidence::Owned { dead: true, .. }`), joining lines under the same 500-byte /
5-line bound (R-J2H06). Verify with a unit test in `service/status.rs` or `service/core/tests/direct_agents.rs` where an
unconsumed launch spec with a dead direct agent and stderr output commits `LastOutcome::Error` containing the stderr
excerpt. **possible_cover**: none **proposed_drop**: none

### observe_entry omits the agent-host socket address when committing Transition::SentinelError for a direct agent

Reviewer record `g17/f5` (finding); location: crates/farhelm-supervisor/src/service/status.rs:821 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If a directly integrated agent's restart could not durably confirm its new host address and the launch then
fails before starting, the supervisor forgets the agent host's socket name, making the failed session's transcript
unreachable after a supervisor restart. **Details**: In `crates/farhelm-supervisor/src/service/status.rs:818-825`, when
`observe_entry` commits `Transition::SentinelError`, it preserves the in-memory host address only from `entry.terminal`:

```rust
let transition = sup.may_record().then(|| Transition::SentinelError {
    inferred,
    detail: detail.clone(),
    address: entry
        .terminal
        .as_ref()
        .map(|terminal| terminal.recorded_address().to_owned()),
});
```

For a directly integrated agent, `entry.terminal` is `None` while `entry.direct` holds the `DirectAgentHandle` (with
`direct.socket()`). When a direct Restart's `ConfirmRunning` write fails transiently
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1922-1927`) or an ambiguous failed Restart publishes
`Launching` with the new host (`direct_agents.rs:2105-2120`), the row in SQLite still has `terminal_address = ''`. If
that launch fails with a sentinel or wrapper error, `observe_entry` commits `LastOutcome::Error` with `address: None`,
leaving `terminal_address` empty on disk.

On the next supervisor restart, `reload_sessions` (`crates/farhelm-supervisor/src/service/core.rs:7533-7553`) checks
`HostName::parse(&row.terminal_address)` and gets `None`, so it starts no runtime for the still-running agent host
(`terminal_missing = true`, Attach returns `NotFound`), breaking R-0HQSX (`CONTRACT/direct-agents.md`) for that session
even though the host is still alive.

(The same omission exists in `crates/farhelm-supervisor/src/service/handlers.rs:1044-1047, 1111-1114` for already-dead
`StopSession`.)

Fix: Populate `address` in `status.rs:821-824` (and `handlers.rs:1044-1047, 1111-1114`) from `entry.terminal` or
`entry.direct.as_ref().and_then(|d| d.socket().file_name()?.to_str().map(str::to_owned))` (or a
`DirectAgentHandle::recorded_address()` helper matching `HostTerminal::recorded_address()`). Verify with a unit test
committing `SentinelError` on a `Launching` `TerminalKind::AgentHost` entry with empty `terminal_address` and checking
the persisted row records the socket name. **possible_cover**: none **proposed_drop**: none

### stop_live_agent reads exit_code only from entry.terminal, discarding a direct agent's observed exit code on StopCompleted

Reviewer record `g17/f8` (finding); location: crates/farhelm-supervisor/src/service/sweep.rs:2199 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Stopping a live directly integrated agent always records `exit_code: None` in its `StopCompleted` transition
even when the agent runtime already observed the exit status, dropping the exit code from the durable record if the host
exits or the supervisor restarts before a later tick enriches it. **Details**: In
`crates/farhelm-supervisor/src/service/sweep.rs:2196-2214`, `stop_live_agent` samples the stopped agent's exit code only
from `entry.terminal`:

```rust
let exit_code = entry.terminal.as_ref().and_then(|host| host.exit_code());
```

For a directly integrated agent, `entry.terminal` is `None` (its host runtime lives in `entry.direct`). Consequently,
`stop_live_agent` always commits `Transition::StopCompleted { stopped_before_start, exit_code: None }`, even when
`entry.direct` already holds `status.core.exit.code` after `reap_process_tree` returns. Although a subsequent ticker
pass can fill in the exit code via monotonic enrichment (`status.rs:615-623`) if the agent host stays connected until
the next 2-second tick, the durable `StopCompleted` record written immediately on Stop (and persisted across an
immediate supervisor restart or host disappearance) omits the exit code. (The same `entry.terminal`-only exit-code
omission appears on the already-dead Stop paths at `handlers.rs:1056, 1097`, tracked alongside `g16`/`g17 f4`.)

Note on the second half of `g16 #65`: `teardown.rs:563-570` passing no pinned child root from `entry.direct` during
Delete sweeps is already recorded in `g17 f3` (`highest`).

Fix: Read the exit code from
`entry.terminal.as_ref().and_then(HostTerminal::exit_code).or_else(|| entry.direct.as_ref().and_then(|d| d.status().core.and_then(|c| c.exit).and_then(|e| e.code)))`
(or share an `entry_exit_code(entry)` helper across `sweep.rs:2199` and `handlers.rs:1056, 1097`). **possible_cover**:
none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g15/f11` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 17
- `g17/f1` (finding, verified), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 2
- `g17/f4` (finding, verified), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 6
- `g17/f5` (finding, verified), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 8
- `g17/f8` (finding, verified), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 20
