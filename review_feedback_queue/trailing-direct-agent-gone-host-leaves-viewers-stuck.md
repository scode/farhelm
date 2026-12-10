# A dead direct-agent host exits its runtime task without detaching viewers, leaving views frozen forever

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

If a directly integrated agent's host process dies while a viewer is open on the session, the viewer is never detached
and never learns the host is gone — its view stays frozen (including any in-progress turn spinner or pending permission
prompt), and every prompt or answer gets a misleading 'try again shortly' refusal forever.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Ended::Gone exits the runtime task without closing state.viewers or clearing state.core, leaving attached viewers stuck forever on a dead host

Reviewer record `g14/l3` (finding); location: crates/farhelm-supervisor/src/direct_agent/runtime.rs:1437-1461,1610-1613
(commit e527fe255).

Revised to use exact repo file line numbers (previous record used patch line offsets).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: If a directly integrated agent's host process dies while a viewer is open on the session, the viewer is never
detached and never learns the host is gone—its view stays frozen (including any in-progress turn spinner or pending
permission prompt), and every prompt or answer the user tries gets a misleading "try again shortly" refusal forever.
**Details**:

- In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1610-1613`, when `run()` receives `Ended::Gone` (the agent
  host process ended, e.g. killed or crashed without a clean agent exit event), it executes
  `set_link(&shared, Link::Gone); return;` without replacing `state.viewers` or clearing `state.core`.
- Unlike `close_shared()` (`runtime.rs:1651-1663`) and `serve()` re-adoption (`runtime.rs:1860-1864`), `Ended::Gone`
  leaves `state.viewers: broadcast::Sender<DirectAgentOutput>` alive inside `Arc<Shared>` (retained by
  `DirectAgentHandle` in `SessionEntry::direct`).
- Concrete failure route:
  1. A viewer attaches to a running direct-agent session (`DirectSender` in `service/direct_stream.rs:138-168` awaits
     `self.events.recv()`).
  2. The agent host dies (`SIGKILL`, crash, external `stop-terminal-hosts`, etc.). `run()` sees `ConnectError::Gone` ->
     `Ended::Gone`, sets `Link::Gone`, and returns.
  3. `DirectSender`'s `self.events.recv()` never receives `RecvError::Closed` and never detaches the viewer. The viewer
     never re-attaches to hit `handle_attach`'s `missing_agent_host` refusal (`service/handlers.rs:1803-1811`).
  4. Every input the viewer subsequently sends hits `DirectAgentHandle::input()` (`runtime.rs:1468-1474`), which sees
     `link != Link::Connected` and replies `"the agent's host is not connected right now; try again shortly"`
     indefinitely.
  5. Additionally, in `DirectAgentHandle::attach()` (`runtime.rs:1437-1461`), the
     `Link::Gone => Err(NotServing("the agent's host is gone"))` branch is only reachable when `state.core` is `None`.
     If `Ended::Gone` fires between `handle_attach`'s `host_missing()` check (`service/handlers.rs:1806`) and
     `handle.attach()` (`service/handlers.rs:1812`), `attach()` returns `Ok` with the stale snapshot and dead broadcast
     receiver instead of refusing.
- Violated contracts: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-ZE9PQ ("An attach to a session whose
  agent host has ended, or that no runtime here drives, is refused as not found, with the way out"),
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` R-05KGH.
- How to verify: Start a runtime against a real agent host, wait for `Connected`, attach via `handle.attach()` keeping
  `live`, shut down or kill the agent host process, wait for `Link::Gone`; `live.recv()` stays pending forever instead
  of returning `Err(RecvError::Closed)`, and `handle.attach()` still returns `Ok(...)`.
- Fix: On `Ended::Gone` in `run()`, acquire `shared.state.lock()`, clear `state.core = None` (or refuse `attach`
  whenever `link == Link::Gone`), and replace `state.viewers = broadcast::channel(1).0` so every attached `DirectSender`
  observes `RecvError::Closed` and detaches. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g14/l3` (finding, verified), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 15
