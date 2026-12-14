# SendPrompt refuses prompts during /clear on a restored overlong-ID run

Reviewed commit: a17b28319fff70a89acff74c0f9ac671bc47ada6

## TLDR

On a restored Antigravity session whose earlier conversation ID was over the 128-byte limit, typing a prompt while
`/clear` is opening a fresh conversation is refused instead of held for the new conversation.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### SendPrompt refuses prompts during an in-flight /clear on a restored overlong-ID run, contradicting R-BWGME and send_queued

Reviewer record `acp-busy-order/l2` (finding, log line 5); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3294`.

Closing lead l2 as finding (parts 2 and 3 about `on_restored` checkpointing/viewer-detach were refuted by
`runtime.rs:636-643` and `runtime.rs:3034-3043`; part 1 is confirmed).

Reviewed commit: a17b28319fff70a89acff74c0f9ac671bc47ada6 Suggested bucket: other (only affects a legacy session
restored from a pre-bound build holding a >128-byte conversation ID during the brief window while `/clear`'s
`session/new` is in flight; no data loss because the prompt is visibly refused and can be resent once `/clear`
completes) Confidence: confirmed proposed_drop: none possible_cover: none Caveats: Trigger requires an existing session
restored from a build prior to `a17b2831` with a conversation ID longer than 128 bytes where the user runs `/clear` and
sends a prompt before the agent answers `session/new`. Also note `R-A6JEC` says "a prompt, a cancel, a mode or a setting
is refused afterwards, naming the bound, while a permission answer and a conversation clear, which do not name the
conversation, still work", which could be read loosely, whereas `R-BWGME` explicitly requires prompts sent while
`/clear` is opening a new conversation to be held for whichever conversation the clear leaves, and `send_queued`
(`acp.rs:2244-2253`) explicitly documents handling prompts held during `/clear` when the clear ends keeping the overlong
conversation. TLDR: When a user runs `/clear` to recover an older ACP session whose conversation ID exceeds 128 bytes,
typing and sending a prompt before the agent finishes opening the new conversation is unexpectedly refused with a
message telling them to run `/clear` (even though `/clear` is already in progress) instead of holding the prompt for the
new conversation. Details:

- At `crates/farhelm-supervisor/src/direct_agent/acp.rs:2477-2481` in commit `a17b28319fff70a89acff74c0f9ac671bc47ada6`
  (`acp.rs:3290-3295` at HEAD `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`), `DirectAgentInput::SendPrompt`
  unconditionally calls `self.refuse_overlong_conversation()?` immediately after checking `Phase::Failed`:
  ```rust
  DirectAgentInput::SendPrompt { text, attachments } => {
      if let Phase::Failed { .. } = self.state.phase {
          return Err("the agent's session is not open".to_string());
      }
      self.refuse_overlong_conversation()?;
  ```
- When `/clear` starts (`AcpDriver::clear`, `acp.rs:1925-1926`), `self.state.phase` becomes `Phase::Clearing` and
  `session/new` is sent, while `self.state.session_id` remains the old >128-byte ID until `new_conversation_opened`
  (`acp.rs:2023`) replaces it.
- During `Phase::Clearing`, `self.takes_prompt_now()` is `false`, so a prompt would not be sent with the old
  conversation ID — it would be queued in `self.state.queued` to be delivered once the new conversation (which
  `accepts_conversation` holds to <=128 bytes) opens (`R-BWGME`).
- Moreover, `AcpDriver::send_queued` (`acp.rs:2244-2253`, patch line 435) explicitly anticipates prompts held during
  `/clear` on an overlong-ID run: its doc comment states it drops "prompts a restore finds held
  (`DirectAgentDriver::on_restored`), and those held for a `/clear` that ends keeping that conversation". Because
  `SendPrompt` rejects all prompts while `self.state.session_id` is overlong even in `Phase::Clearing`, no live prompt
  can be held during `/clear`, and the user receives the contradictory refusal
  `"this conversation's ID is longer than the 128 bytes Farhelm sends to the agent; /clear starts a new conversation once the agent is idle, and Replace starts the session over"`
  while `/clear` is already running.
- Verification: In a unit test on `AcpDriver`, restore an idle session with a 200-byte `session_id`, send
  `DirectAgentInput::NewConversation` (putting it in `Phase::Clearing`), and send `DirectAgentInput::SendPrompt` before
  answering `session/new`; observe `Err(...)` advising `/clear` instead of `Ok(())` queueing the prompt.
- Fix: Guard `self.refuse_overlong_conversation()?` in `DirectAgentInput::SendPrompt` with
  `if self.state.phase != Phase::Clearing { self.refuse_overlong_conversation()?; }`. If `session/new` succeeds,
  `new_conversation_opened` validates the new ID <= 128 bytes and delivers the queued prompt; if `/clear` fails and
  keeps the old overlong conversation, `keep_conversation` -> `send_queued` already drops the queued prompt with a
  warning naming it.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-busy-order/l2` (finding), group `acp-busy-order`, findings log line 5
