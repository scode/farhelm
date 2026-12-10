# Direct-agent host connection, orderly-stop settling, and unreported-host shutdown have three lifecycle/protocol mismatches

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

In the supervisor's agent-host plumbing: any first-Info failure (timeout, close, or I/O error) is misclassified as
`Unavailable::Malformed`; orderly stop treats a shutdown-closed direct runtime as settled without waiting for its
`.held` mark and closes direct runtimes after holds rather than during checkpoint gathering; and `end_unreported_host`
uses terminal-host's protocol version and encoder when shutting down agent hosts.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### AgentConnection::connect_with classifies all first-Info failures (timeout, close, I/O) as Unavailable::Malformed

Reviewer record `g15/f1` (finding); location: crates/farhelm-supervisor/src/hosts/agent_client.rs:306-311 (commit
e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: When an agent host times out, closes the connection, or hits an I/O error on its initial `Info` request during
connect, Farhelm misclassifies and reports it as a malformed protocol answer instead of a timeout/close/I/O error.
**Details**: In `crates/farhelm-supervisor/src/hosts/agent_client.rs:302-312`, `AgentConnection::connect_with` runs
`connection.info(&mut |_| {}).await` immediately after `Welcome` and maps every `Err(error)` indiscriminately to
`ConnectError::Unavailable { reason: Unavailable::Malformed(format!("its first Info failed: {error}")), peer }`. By
contrast, `Unavailable` has dedicated `Timeout`, `Closed`, `Io`, and `Refused` variants, and `hosts/terminal.rs:615-621`
treats `Unavailable::Malformed` as a permanent (non-passing) error while `Timeout`/`Closed`/`Io` are passing. Current
callers of `AgentConnection::connect_with` (`direct_agent/runtime.rs:1597-1604`, `service/core/direct_agents.rs`) do not
currently branch on `Unavailable::Malformed` (they retry all non-`Gone` errors in runtime, or fail the verb with the
formatted string), so the user-visible impact today is a misleading diagnostic claiming the host sent a malformed answer
when it actually timed out or closed. However, it also creates a latent trap if `direct_agent::runtime` later inspects
`Unavailable` variants to stop retrying non-passing errors (as `R-HVSQB` does for terminal hosts). Fix by mapping
`ClientError` variants to the corresponding `Unavailable` variants (`Timeout` -> `Timeout`, `Closed` -> `Closed`, `Io`
-> `Io`, `Host` -> `Refused`, `Malformed` -> `Malformed`, etc.). **possible_cover**: none **proposed_drop**: none

### hold_settled treats a shutdown-closed direct-agent runtime as settled without waiting for its .held mark, and stop_in_order closes direct runtimes after holds rather than during checkpoint gathering

Reviewer record `g15/f4` (finding); location: crates/farhelm-supervisor/src/service/core.rs:8263-8271,17159-17163
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: During an orderly supervisor stop in the macOS versioned layout, a direct-agent launch that finishes spawning
while shutdown is already underway has its hold wait skipped prematurely, widening the window where an upgrade can prune
its binary version before the session locks it; also `stop_in_order`'s actual phase ordering contradicts
`direct_agent/INTERNALS.md` R-4TAK1. **Details**: Two closely related issues in
`crates/farhelm-supervisor/src/service/core.rs`:

1. In `hold_settled` (`core.rs:8263-8271`), `PendingPane::Direct(status)` returns `true` as soon as
   `status.link == Link::Closed`, with comment
   `// the agent exited, its host ended, or its runtime was closed (a failed start or a Delete)`. However, during an
   orderly stop (`stop_in_order`, `core.rs:17136-17164`), `checkpoint_hosts_for_exit` sets `stopping = true` _before_
   `wait_for_pending_holds` runs. Any direct-agent create or Restart that calls `track_pending_direct_hold`
   (`direct_agents.rs:788`) and then reaches `publishable_direct` (`core.rs:12442` or `direct_agents.rs:1946`) while
   `stopping == true` has its runtime immediately closed (`host.handle.close()`), even though its agent host is still
   running and its `farhelm internal hold` step may not yet have written `.held`. When `wait_for_pending_holds` then
   polls `hold_settled`, it sees `Link::Closed` and stops waiting immediately instead of waiting up to
   `PENDING_HOLD_WAIT` for the `.held` mark. (Per `session_hold.rs:34-39`, an unheld launch fails visibly on prune and
   can be retried, so this is `other`, not `highest`.)
2. `direct_agent/INTERNALS.md` R-4TAK1 states "An orderly supervisor stop closes every runtime while the terminal hosts'
   checkpoints are gathered" (repeated in `direct_agents.rs:44-46`), whereas `stop_in_order` (`core.rs:17137-17163`)
   actually runs `close_direct_agents` _after_ `wait_for_pending_holds`, alongside `close_host_terminals` under
   `HOST_CLOSE_WAIT` (1 s) rather than alongside `checkpoint_hosts_for_exit` (10 s). (In fact, running
   `close_direct_agents` after `wait_for_pending_holds` is the only reason non-late direct launches don't also hit issue
   #1!)

Fix: Distinguish a shutdown-induced runtime close from a failed-start/Delete close (e.g. don't short-circuit
`hold_settled` on `Link::Closed` when the host was left alive for shutdown, or check only `read_mark` /
`direct_agent_running == Some(false)` once stopping), and update `direct_agent/INTERNALS.md` R-4TAK1 and
`direct_agents.rs:44-46` to match `stop_in_order`'s real phase order. **possible_cover**: none **proposed_drop**: none

### hosts/spawn.rs::end_unreported_host uses terminal_host::protocol::PROTOCOL_VERSION and encode_client to shut down agent hosts too

Reviewer record `g15/f9` (finding); location: crates/farhelm-supervisor/src/hosts/spawn.rs:748-752 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Unfinished-start cleanup for agent hosts sends `Hello` and `Shutdown` encoded with the terminal host's
protocol version rather than the fixed version-1 lifecycle codec, so bumping `terminal_host::protocol::PROTOCOL_VERSION`
in a future release will silently break cleanup of unfinished agent-host starts. **Details**: In
`crates/farhelm-supervisor/src/hosts/spawn.rs:619` and `733-765`, `StartingHost::finish` shares `end_unreported_host`
across both `Flavor::Terminal` and `Flavor::Agent`. At lines 748-752, `end_unreported_host` builds its take-over
`Hello` + `Shutdown` using `terminal_host::protocol::encode_client` and `terminal_host::protocol::PROTOCOL_VERSION`:

```rust
let mut request = encode_client(&ClientMessage::Hello {
    version: PROTOCOL_VERSION,
    take_over: true,
});
request.extend(encode_client(&ClientMessage::Shutdown));
```

By contrast, `hosts/client.rs:72-77` and `1165-1168` carefully isolate the fixed version-1 lifecycle codec
(`hosts/lifecycle.rs`, `R-6Z86Z`) and assert `agent_host::protocol::PROTOCOL_VERSION == lifecycle::LIFECYCLE_VERSION`
specifically because a future terminal-host protocol version bump must not break stopping an agent host.
`end_unreported_host` works today only because both hosts happen to be at protocol version 1, with no compile-time guard
if `terminal_host::protocol::PROTOCOL_VERSION` advances.

Fix: Use `super::lifecycle::hello()` and `super::lifecycle::shutdown()` (or the `Flavor`-appropriate protocol codec) in
`end_unreported_host`. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g15/f1` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 1
- `g15/f4` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 6
- `g15/f9` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 14
