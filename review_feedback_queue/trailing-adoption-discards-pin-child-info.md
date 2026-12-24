# Direct-agent adoption discards `pin_child`'s fresher `Info`, leaving inherited inputs permanently unsettled

Reviewed commit: 909dc731005753015498423a5bfc2056f7d29f78

## TLDR

When a supervisor reconnects to a direct agent host that still has unwritten input from an earlier connection, if the
host finishes writing that input or the agent's stdin closes while the child stays running during the child-pinning
step, the runtime reconciles against a stale pre-pin snapshot and then never polls to settle those inherited messages.
If stdin closed during that window, you get no lost-input warning, an in-flight `/clear` can stay wedged indefinitely,
and a broken-stdin startup never fails after its five-second grace. If the input finished writing while output was
deferred near the intent cap, the session can stay wedged refusing input and output until reconnect.

## Details

Bucket: `high` (permanent wedge of an in-flight `/clear` or deferred session and silent loss of broken-stdin warnings or
startup failure; no established loss of user-owned work, credentials, or processes beyond what an already-broken stdin
discarded, so not `highest`). From the trailing review of
`9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Adoption discards `pin_child`'s fresher `Info`, stranding `Delivery::Inherited` intents

Reviewer record `supervisor-direct-agent-delivery/f1` (finding, log line 6; revised from line 1 during Turn 2
synthesis); location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:3637`.

- Reviewed commit: `0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (group commit `909dc731005753015498423a5bfc2056f7d29f78`,
  `#5733`)
- Suggested bucket: `high`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `serve()` receives `info` from
`AgentConnection::connect_with` (line 3309), which initializes `connection.input` via `InputFlight::connected(&info)`
(`crates/farhelm-supervisor/src/hosts/agent_client.rs:312`). If earlier input is still pending
(`input_written < input_accepted && stdin == StdinState::Open`), `connection.input_drained()` starts `false`.

Before reading the stream, `serve()` pins the host's child at lines 3637-3653:

```rust
let child = match pin_child(&mut connection).await {
    Ok((Child::Running(root), _)) => Some(root),
    Ok((Child::Reaped, pinned)) => {
        info.child_exit = info.child_exit.or(pinned.child_exit);
        None
    }
    ...
```

`pin_child` (`crates/farhelm-supervisor/src/hosts/terminal.rs:2758-2788`) issues at least two
`AgentConnection::ask_info()` calls for a running child (`crates/farhelm-supervisor/src/hosts/agent_client.rs:647-653`),
each calling `AgentConnection::info` (`agent_client.rs:358-370`), which calls `self.input.observe(&info)`
(`agent_client.rs:172-176`). If the pending input finishes writing (`input_written == input_accepted`) or stdin closes
(`stdin == StdinState::Closed`) before `pin_child` returns `Child::Running`, `connection.input.drained` becomes `true`.
However, `serve()` discards `pinned` and passes the stale pre-pin `info` to `core.reconcile(&info)` at line 3741.

Because `info` still reports `input_written < input_accepted` and `stdin == Open`, `core.reconcile(&info)` classifies
those already-written or already-discarded messages as `Delivery::Inherited { .. }` (`runtime.rs:1935-1938`). Then, in
`serve()`'s main loop at lines 3868-3869:

```rust
let ask_info = !connection.input_drained()
    && with_core(shared, |core| core.has_inherited() || core.has_unsent()) == Some(true);
```

Because `connection.input_drained()` is already `true`, `ask_info` is permanently `false`, so `poll.tick()` never fires
and `core.settle_inherited(&info)` (line 3898) never runs on this connection, breaking the invariant documented on
`Core::has_inherited` in `909dc731005753015498423a5bfc2056f7d29f78` (`runtime.rs:2015-2021`). (When `pin_child` returns
`Child::Reaped`, `info.child_exit` is updated so replay waits for `Exited`, which drains intents via `on_exited` /
`end_driver`.)

Concrete consequences when the child stays running:

1. **Stdin closed during `pin_child`**: `reconcile` misses `stdin == StdinState::Closed`, so `core.lost(kind)` is never
   called for the discarded inherited intent(s) and `core.input_lost` is never set during startup. Even if a subsequent
   `Input` is sent on this connection and acknowledged with `InputOutcome::Discarded`, `Core::acknowledged`
   (`runtime.rs:2086-2090`) only removes the exact `i.end() == Some(end)` intent and never settles earlier `Inherited`
   intents. This violates `R-650Q4` (missing lost-input warning and missing startup broken-stdin failure after 5s) and
   `R-BWGME` (a discarded `/clear` or `ClearSetup` never calls `driver.on_undelivered`, leaving the clear wedged in
   `Clearing` forever).
2. **Pending input finished writing during `pin_child`**: `Inherited` intents stay in `core.intents` until some later
   `Input` is sent and acknowledged `Written` (whose `retain` sweeps `e <= end`). If no later input can be sent (for
   example, output was deferred near `MAX_INTENTS` / `MAX_INTENT_BYTES` and viewer input is refused), `core.intents`
   never shrinks, `deferral_can_end()` stays `false`, and the session stays wedged until reconnect.

How to verify (source-based; not executed): inspect `runtime.rs:3637-3653`, `3741`, `3868-3869` alongside
`agent_client.rs:172-176`, `358-370`, `647-653` and `terminal.rs:2758-2788`. A unit or integration test that reconnects
while an earlier `Input` is pending and closes stdin (or drains the pipe) on a still-running child between
`connect_with`'s first `Info` and `pin_child`'s second `Info` will observe `core.has_inherited() == true` while
`connection.input_drained() == true`, with no lost-input warning or settlement.

Fix: update `info = pinned` from `pin_child` in both `Ok((Child::Running(root), pinned))` and
`Ok((Child::Reaped, pinned))` (since this connection already took over at `Welcome` and has sent no
`Read`/`Checkpoint`/`Input`, `tag`, `checkpoint_seq`, `checkpoint_offset`, and `input_accepted` are unchanged while
`input_written`, `stdin`, `end`, `tail_start`, and `child_exit` are strictly fresher). Also decouple `ask_info` in
`serve()` so `core.has_inherited()` always polls `Info` regardless of `connection.input_drained()`:
`with_core(shared, |core| core.has_inherited() || (!connection.input_drained() && core.has_unsent())) == Some(true)`.

### Provenance

Trailing code review of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `supervisor-direct-agent-delivery/f1` (finding), group `supervisor-direct-agent-delivery`, findings log line 6
  (initial record at line 1)

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-runtime-3/f4`, `sup-direct-runtime-2/f1`.

Two reviewers of `4e37eb7dfda23b360aa77897bab84c00336c7631` reported this again (from reading the source; serve()'s
polling gate is at `direct_agent/runtime.rs:4212`). They add:

- A more common consequence: when the pending input finished writing during the pin, the message stays in the record
  until a later input is acknowledged. If the agent exits first, `end_driver` (`runtime.rs:1417-1432`) warns that the
  prompt "was not delivered: the agent ended", although the agent received it. The user may send the same work again.
- What a stuck /clear does: new prompts queue behind it and send nothing, another /clear discards them but asks the
  agent for nothing (R-BWGME), and Restart refuses while the clear holds a prompt and the agent runs (R-BQ832). The way
  out is Stop, or a /clear and then Restart.
- The window is normally a few milliseconds. A child that cannot be read stretches it by up to 10 tries of 20 ms.
- `resume_deferred_output` does not pin the child, so it is not affected. R-KMFRF says the runtime does not rely on two
  Infos around a Read, which does not accept this.
- A runtime test needs a scripted host that answers the first Info with written below accepted and the later ones with
  them equal.
