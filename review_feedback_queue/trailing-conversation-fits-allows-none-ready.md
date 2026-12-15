# conversation_fits() returns true for session_id == None in Ready/Configuring, so a restored pre-#5556 session opened without a sessionId still sends null

Reviewed commit: b26a3c63594873863aa7ade6337d2cdc939dfb38

## TLDR

A direct-agent session saved by an earlier build after the agent opened without returning a conversation ID still sends
`"sessionId": null` on every prompt, cancel, and setting change after upgrade instead of refusing work and guiding the
user to `/clear` or Replace.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### conversation_fits() returns true for session_id == None in Ready/Configuring, so a restored pre-#5556 session opened without a sessionId still sends null

Reviewer record `direct-agent-runtime-hardening/f5` (finding, log line 7); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:1413`.

Reviewed commit: b26a3c63594873863aa7ade6337d2cdc939dfb38 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: A direct-agent session saved by an earlier build after the agent opened without
returning a conversation ID still sends `"sessionId": null` on every prompt, cancel, and setting change after upgrade
instead of refusing work and guiding the user to `/clear` or Replace. Details: Commit
b26a3c63594873863aa7ade6337d2cdc939dfb38 hardened `opened()`
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:1625-1648`) to reject four unusable opening states: `None` (no
`sessionId` returned by `session/new`), empty `""`, control characters, and `>128` bytes. For sessions saved by earlier
builds before those checks existed, it extended `conversation_fits()` (`acp.rs:1413-1418`) and
`unsendable_conversation()` (`acp.rs:1423-1437`) to block sends on empty, control-character, and >128-byte IDs:

```rust
fn conversation_fits(&self) -> bool {
    self.state
        .session_id
        .as_deref()
        .is_none_or(sendable_conversation)
}
```

Because `conversation_fits()` treats `None` as valid regardless of phase, a checkpoint saved by an earlier build in
`Phase::Ready` or `Phase::Configuring` with `session_id: None` (the exact pre-#5556 failure mode described in
`an_opening_without_a_usable_conversation_fails_the_start` at `acp/tests.rs:6934`) still passes `conversation_fits()`.
It therefore does not drop queued prompts in `on_restored()`, does not fail remaining startup steps in
`next_startup_step()`, and still sends `"sessionId": null` (`acp.rs:1313-1318`) on `SendPrompt`, `CancelTurn`,
`SetMode`, and `SetConfigOption`.

Fix: Treat `session_id == None` as unsendable in `conversation_fits()` whenever `self.state.phase` is past opening
(`Phase::Configuring | Phase::Ready | Phase::Clearing`), while keeping `None` allowed in
`Phase::NotStarted | Phase::Initializing | Phase::Opening` so prompts typed while starting still queue; add a `None` arm
to `unsendable_conversation()` explaining that the session has no conversation ID.

How to verify: In `acp/tests.rs`, restore a `Phase::Ready` checkpoint with `session_id: null` and send a
`DirectAgentInput::SendPrompt`; `on_input` succeeds and emits `session/prompt` with `"sessionId": null`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-hardening/f5` (finding), group `direct-agent-runtime-hardening`, findings log line 7
