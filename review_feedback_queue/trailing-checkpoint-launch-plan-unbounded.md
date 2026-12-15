# Checkpoint restore bounds StartupStep::Prompt to 64 KiB but leaves LaunchPlan fields (initial_prompt, cwd, system_prompt_append) completely unbounded

Reviewed commit: b26a3c63594873863aa7ade6337d2cdc939dfb38

## TLDR

The checkpoint hardening that caps a restored initial prompt to 64 KiB can be bypassed if the checkpoint was saved
before the session finished opening, because the launch plan's own initial prompt, working directory, and system prompt
text are never bounded on restore; a corrupt or hostile checkpoint can then emit an outbound message larger than the
agent host's 1 MiB input limit and wedge the session.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Checkpoint restore bounds StartupStep::Prompt to 64 KiB but leaves LaunchPlan fields (initial_prompt, cwd, system_prompt_append) completely unbounded

Reviewer record `direct-agent-runtime-hardening/f3` (finding, log line 4); location:
`crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:395`.

Reviewed commit: b26a3c63594873863aa7ade6337d2cdc939dfb38 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: The checkpoint hardening that caps a restored initial prompt to 64 KiB can be bypassed
if the checkpoint was saved before the session finished opening, because the launch plan's own initial prompt, working
directory, and system prompt text are never bounded on restore; a corrupt or hostile checkpoint can then emit an
outbound message larger than the agent host's 1 MiB input limit and wedge the session. Details: Commit
b26a3c63594873863aa7ade6337d2cdc939dfb38 added `MAX_RESTORED_PROMPT_BYTES` (64 KiB) in
`crates/farhelm-supervisor/src/direct_agent/acp.rs:243-247, 1120-1127` to bound `StartupStep::Prompt { text }` during
`AcpDriver::restore`, specifically so a restored step cannot violate `STEP_BOUND` (`512 KiB`) under `R-HADPJ` ("Restored
blobs are untrusted").

However, `checkpoint::decode_body` (`crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:395-470`) deserializes
`body.plan` (`LaunchPlan` in `crates/farhelm-supervisor/src/direct_agent/driver.rs:28-63`) with no length bounds on
`plan.initial_prompt`, `plan.cwd`, or `plan.system_prompt_append`. When a checkpoint is restored while the driver is
still in `Phase::NotStarted`, `Phase::Initializing`, or `Phase::Opening` (`state.startup` is empty):

1. `AcpDriver::restore`'s `StartupStep::Prompt` check does not trigger.
2. `open_with()` (`acp.rs:1535-1541`) embeds `plan.cwd` and `plan.system_prompt_append` directly into the outgoing
   `session/new` / `session/resume` / `session/load` JSON-RPC message.
3. When the opening answers, `opened()` (`acp.rs:1741-1743`) copies `plan.initial_prompt` directly into
   `StartupStep::Prompt { text }` and `next_startup_step()` sends it via `send_prompt`.

A multi-megabyte `plan.initial_prompt`, `plan.cwd`, or `plan.system_prompt_append` inside a <=16 MiB checkpoint blob
passes `checkpoint::decode` and `AcpDriver::restore`, then emits a single outbound message exceeding
`STEP_OWN_MESSAGE_BYTES` (512 KiB) and `agent_host::protocol::MAX_INPUT` (1 MiB). Once recorded as an intent, it fails
`Input` framing and makes the next checkpoint restore fail with `"an unwritten message outside 1 to MAX_INPUT bytes"`.

Fix: Bound `body.plan.initial_prompt`, `body.plan.cwd`, and `body.plan.system_prompt_append` in
`checkpoint::decode_body` (e.g., `initial_prompt` <= 64 KiB, `cwd` <= `DIRECT_AGENT_MAX_PATH_BYTES` or 64 KiB,
`system_prompt_append` <= 64 KiB, keeping the encoded `session/new` and `session/prompt` messages within
`STEP_OWN_MESSAGE_BYTES` even under 6x JSON escaping).

How to verify: Take an `initial.blob` or `Phase::Initializing` checkpoint, set `plan.initial_prompt` (or `plan.cwd`) to
`"x".repeat(2 * 1024 * 1024)`, decode with `checkpoint::decode` and `AcpDriver::restore`, drive through `initialize` and
`session/new`, and observe an outbound intent exceeding `STEP_OWN_MESSAGE_BYTES` and `agent_host::protocol::MAX_INPUT`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-hardening/f3` (finding), group `direct-agent-runtime-hardening`, findings log line 4
