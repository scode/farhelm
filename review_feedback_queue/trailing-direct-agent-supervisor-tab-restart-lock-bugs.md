# Direct-agent tab open, shutdown lock check, and conversation validation skip three supervisor guards

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

Three guard omissions in supervisor direct-agent operations: opening a shell tab accepts `Link::Connecting`, allowing
tabs on gone or unreadable agent hosts; two Restart rollback paths check `hosts_stopping` outside the sessions lock; and
direct-agent `restart_offer` and `restart_direct_session` skip stored/reported conversation ID validation.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### open_tab accepts Link::Connecting on direct-agent sessions, allowing tabs to open on restart-gap (gone) or unreadable agent hosts

Reviewer record `g15/f7` (finding); location: crates/farhelm-supervisor/src/service/core.rs:14654-14668 (commit
e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Right after a supervisor restarts (or while a direct-agent runtime is still verifying its host), opening a
terminal tab on a direct-agent session succeeds even if the agent's host has already ended (restart gap) or is
unreadable, instead of refusing with restart-first or unreadable-host advice. **Details**: In
`crates/farhelm-supervisor/src/service/core.rs:14654-14668` (`open_tab`), the agent-host liveness gate allows both
`Link::Connecting` and `Link::Connected`:

```rust
(None, Some(direct)) => {
    match direct.status().link {
        crate::direct_agent::runtime::Link::Connecting
        | crate::direct_agent::runtime::Link::Connected => {}
        crate::direct_agent::runtime::Link::Gone
        | crate::direct_agent::runtime::Link::Closed => {
            return Err(restart_first());
        }
        crate::direct_agent::runtime::Link::Unavailable { reason, .. } => {
            return Err(unreadable(&reason));
        }
    }
    None
}
```

Unlike terminal hosts (where reload synchronously scans and resolves every host's liveness before `serve()` binds its
socket), `reload_sessions_with_hosts` (`core.rs:7536`) spawns `start_reloaded_runtime` asynchronously with initial state
`Link::Connecting`. While `AgentConnection::connect_with` is running (up to 3 s `REFUSAL_WINDOW` for a stale socket left
by a killed host, or 5 s `CONNECT_DEADLINE` for an unresponsive host) — and also inside `direct_agent/runtime.rs:1599`
while `serve()` is still reading the checkpoint and checking `tag_is_adoptable` on a host with a foreign tag or
newer-Farhelm checkpoint — `direct.status().link` is `Link::Connecting`. Calling `open_tab` during that window bypasses
the gate and opens a shell tab beside a gone (restart-gap) or unreadable direct-agent host, violating
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` `R-HHQBD` ("Opening a tab requires the agent's host
(terminal host or agent host) to still run (its program or its final screen or transcript); an ended host is the restart
gap and an unreadable one refuses the open"). (Minor wording nit in the same block at `core.rs:14628`: `unreadable` says
`"agent terminal host"` even for a direct agent's agent host.)

Fix: Either wait briefly for `direct`'s `status` watch to leave `Link::Connecting` (bounded, refusing as unreadable if
still connecting) or refuse `Link::Connecting` when no `core` has been adopted yet. **possible_cover**: none
**proposed_drop**: none

### reopen_previous_runtime and publish_ambiguous_direct_restart check hosts_stopping outside sessions lock, violating R-4TAK1

Reviewer record `g16/f1` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:2063-2090
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If a supervisor stops while a direct-agent Restart is rolling back or recording an ambiguous failure, or while
a failed Delete is reopening its runtime, the stopping supervisor can publish a new agent-host runtime after its
shutdown sweep already ran, leaving an open connection to the agent host during exit that can briefly contend with the
replacement supervisor. **Details**:

- `crates/farhelm-supervisor/src/service/core/direct_agents.rs:2056-2093` (`reopen_previous_runtime`) and
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:2105-2135` (`publish_ambiguous_direct_restart`) both
  check `!self.hosts_stopping()` and call `self.start_direct_runtime(...)` _before_ acquiring
  `self.sessions.lock().await`.
- By contrast, `checkpoint_hosts_for_exit_with_slots`
  (`crates/farhelm-supervisor/src/service/core/host_handover.rs:306-309`) sets `self.stopping = true` under
  `self.sessions.lock().await`, and `restart_direct_session` (`direct_agents.rs:1943-1948`) properly gates publication
  under that lock via `self.publishable_direct(...)`.
- This violates `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-4TAK1: "The stop sets `stopping` under the
  session map's lock before it closes anything, so a create or Restart that publishes a runtime afterwards must close it
  at publication (`publishable_direct`), as `publishable` does for a terminal host; otherwise that runtime would hold
  the host past the stop."
- Concrete race: (1) `reopen_previous_runtime` or `publish_ambiguous_direct_restart` sees `hosts_stopping() == false`
  and spawns a new `DirectAgentHandle` runtime; (2) `stop_in_order` sets `stopping = true` under `self.sessions.lock()`
  and runs `close_direct_agents` over the current session map; (3) the handler then acquires `self.sessions.lock()` and
  inserts the live, unclosed `DirectAgentHandle` into `sessions`, which is never closed before process exit.
- How to verify: inspect lines 2063-2090 and 2119-2133 vs `publishable_direct` at line 930 and `restart_direct_session`
  at line 1943.
- Fix: acquire `self.sessions.lock().await` first, then check `self.hosts_stopping()` (or pass the started `DirectHost`
  through `self.publishable_direct(...)` while holding the lock) before inserting into `sessions`. **possible_cover**:
  none **proposed_drop**: none

### Direct-agent restart_offer and restart_direct_session skip accepts_stored_conversation / accepts_reported_conversation validation

Reviewer record `g17/f7` (finding); location: crates/farhelm-supervisor/src/agent_kind/mod.rs:2268 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: A directly integrated agent's stored conversation ID is never re-validated on read (and its in-memory runtime
fallback on Restart is not validated either), so an unresumable/reserved/malformed stored ID is offered as resumable
(`RestartOffer::Resume`) and a raw agent-reported ID rejected by capture admission can still be passed to
`session/resume` / `session/load` on Restart. **Details**:

1. In `crates/farhelm-supervisor/src/agent_kind/mod.rs:2268-2276`, `IntegrationSnapshot::restart_offer` short-circuits
   `StreamKind::DirectAgent`:

```rust
match self.kind.stream_kind() {
    farhelm_proto::StreamKind::DirectAgent => {
        return match captured {
            Some(_) => RestartOffer::Resume,
            None => RestartOffer::NotCaptured,
        };
    }
    farhelm_proto::StreamKind::Grid => {}
}
```

Unlike `plain_id_offer` (`agent_kind/mod.rs:2356-2369`), which filters `captured` with
`is_plausible_conversation_id(id) && !is_reserved_locator_token(id)`, the `DirectAgent` branch accepts ANY `Some(_)`
(including empty strings, option-shaped tokens, control characters, or reserved locator tokens such as `codex:` /
`claude:` / future locator formats). It also leaves the `AgentKind::AntigravityAcp` arm at `agent_kind/mod.rs:2334`
unreachable dead code. 2. While shipped SQLite write paths currently guard direct-agent writes
(`record_direct_conversation` at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1505` calls
`accepts_reported_conversation`, `restart_direct_session` at `direct_agents.rs:1605-1612` refuses switching between
terminal and direct agents, `begin_relaunch_named` clears `captured_conversation` on Replace, and hooks are rejected for
`DirectAgentIntegration`), skipping validation on read directly violates
`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` **R-V4QDG** ("A raw report is checked with
`accepts_reported_conversation`; a stored value read back is checked with `accepts_stored_conversation`"). 3. In
addition, `Supervisor::restart_direct_session` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1615-1623`)
reads both `snapshot.captured_conversation` and the in-memory fallback `old_status.core.conversation` without checking
`accepts_stored_conversation` / `accepts_reported_conversation`. Because `acp.rs:1729-1733` exposes the raw `sessionId`
string returned by the agent's `session/new` without validating it, if an agent reports an ID that
`record_direct_conversation` (`direct_agents.rs:1505-1509`) explicitly refuses to store, `restart_direct_session` still
pulls that rejected ID out of `old_status.core.conversation` and passes it to `session/resume` / `session/load`
(`acp.rs:701`).

Contract violated: `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` R-V4QDG.

Fix: In `IntegrationSnapshot::restart_offer` (`agent_kind/mod.rs:2270-2273`), filter `captured` through
`accepts_stored_conversation(self.kind, id)` before returning `RestartOffer::Resume`. In `restart_direct_session`
(`direct_agents.rs:1617-1623`), filter `snapshot.captured_conversation` with `accepts_stored_conversation` and
`old_status.core.conversation` with `accepts_reported_conversation`. Add unit tests covering invalid/reserved stored IDs
in `restart_offer` and a rejected raw `core.conversation` on direct Restart. **possible_cover**: none **proposed_drop**:
none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g15/f7` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 12
- `g16/f1` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 2
- `g17/f7` (finding, verified), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 12
