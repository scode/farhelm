# Direct-agent runtime marks itself connected and serves stale checkpoints before replaying the host journal

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

After a supervisor restart or host reconnect, Farhelm marks a directly integrated agent connected and starts serving
viewers, status, and agent-delivered prompts from its stale checkpoint before replaying the host's buffered output.
Prompts can slip past a pending permission request or into an already-exited agent, viewers see stale prompts, and a
startup handshake can fire into an exited child.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### serve() publishes Link::Connected and accepts inputs/attaches/prompts before replaying the host's journal tail to info.end

Reviewer record `g14/f3` (finding); location: crates/farhelm-supervisor/src/direct_agent/runtime.rs:1888-1978 (commit
e527fe255).

Revised to use exact repo file line numbers (previous record used patch line offsets).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: After a supervisor restart or host reconnect, Farhelm marks a directly integrated agent session connected and
starts serving viewers, status, and agent-delivered prompts from its stale checkpoint before replaying the host's
buffered output—allowing prompts to slip past a pending permission request or into an already-exited agent, exposing
stale permission prompts to viewers, and firing the startup handshake into an already-exited child. **Details**:

- In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1888-1915`, `serve()` installs the freshly decoded `core`
  into `state.core` and immediately calls `set_link(shared, Link::Connected)` and `refresh(shared)` (lines 1890-1891)
  **before** calling `connection.next_event()` to replay any records between `checkpoint_offset` and `info.end`.
- Then, inside the main `loop`, each `tokio::select!` iteration processes only one `AgentEvent` while also servicing
  `shared.wake.notified()` and calling `flush()` (which checkpoints and sends newly arrived inputs) ahead of finishing
  the tail replay.
- Concrete failure routes:
  1. **Prompts delivered into Waiting / Exited / Failed sessions**: While the tail from `checkpoint_offset..info.end`
     has not yet been replayed, `DirectAgentHandle::status()` reports `Link::Connected` with the pre-replay checkpoint's
     status (`Running` / `Idle`). If the tail contains a `session/request_permission` (making the real state `Waiting`),
     an `Exited` record, or a startup failure, `prompt_direct_agent` (`service/core.rs:2342-2369`) accepts the prompt
     and reports success to the calling agent (violating `CONTRACT.md` R-D4659: prompts must be refused while the agent
     waits on the user or has ended), and `flush()` may even checkpoint and transmit it before the tail is replayed.
  2. **Stale viewer snapshots & actions**: `DirectAgentHandle::attach()` immediately serves a snapshot of the
     un-replayed checkpoint (potentially showing permission requests already resolved/withdrawn by a `Gap` in the tail,
     or old transcript before a `session/load` replay in the tail) and accepts `DirectAgentHandle::input()` against that
     stale state.
  3. **Spurious `SessionsChanged` and stale liveness**: `refresh(shared)` publishes `Link::Connected` + pre-replay
     `CoreStatus`, so `direct_evidence` (`service/status.rs:156`) reports `Owned { dead: false }` and
     `watch_direct_status` marks `SessionsChanged` before any buffered `Exited` or `Failed` record in the tail is
     processed.
  4. **Premature `caught_up` when `info.child_exit.is_some()` at `info.end`**: `caught_up()` (`runtime.rs:1976-1978`)
     checks only `core.offset() >= info.end`. When a child exits with 0 bytes of output
     (`info.end == 0 && info.child_exit.is_some()`), `caught_up` returns `true` immediately after `CheckpointRecord` and
     before the `Exited` record (at offset 0) is read from the stream. `serve()` calls `core.begin(now_ms())`,
     checkpoints `initialize`, and sends `Input(initialize)` to a dead child (which `agent-host` discards with
     `InputAck(Discarded)`, emitting a spurious
     `"A protocol message was not delivered: the agent stopped reading its input"` notice).
- Violated contracts: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-D4659 (refuse prompts while waiting on
  user or ended), R-ZE9PQ (attach refused while not ready to serve), R-2G0T3 (replay feeds buffered output before acting
  on pending permissions); compare terminal hosts' `R-ZF624` / `R-21907` which gate readiness on catching up with the
  host's journal.
- How to verify: Start an agent host whose child writes a `session/request_permission` (or exits with 0 output) after
  the initial checkpoint while no runtime is connected, then start `DirectAgentHandle::start(...)` and observe
  `Link::Connected` / `status()` / `attach()` / `input()` before `next_event()` drains the tail (for the 0-output exit
  case, `core.begin()` sends `initialize` and triggers a `Discarded` input notice even though `info.child_exit` was
  already `Some`).
- Fix: In `serve()`, drain all initial tail records up to `info.end` (and until `Exited` is processed when
  `info.child_exit.is_some()`, or until a follow-up `info` barrier confirms all buffered records through `info.end`
  including zero-offset `Exited`/`StreamClosed` have been consumed) on the local `core` **while `link` is still
  `Link::Connecting`**, before installing `state.core = Some(core)`, calling `set_link(shared, Link::Connected)`, and
  entering the live loop. (If `core.ended()` after replay, `core.begin()` is already a no-op.) **possible_cover**: none
  **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g14/f3` (finding, verified), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 17
