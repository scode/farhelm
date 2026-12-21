# ACP tool call preceded by content-less permission request omits start time and can emit finish time

Reviewed commit: 3fc1d8c73f54a3559f3d4eb6d48d6d753c4516f9

## TLDR

When a directly integrated agent asks permission for a new tool call before sending its tool-call start, and the
permission request carries no diff/body or file paths, the supervisor never records a start time when the tool call
actually starts. As a result, no live elapsed timer appears while the tool runs and no duration appears once it
finishes. If the agent's first tool-call report for that call already marks it complete, the supervisor also records a
finish time on a call first reported complete.

## Details

Bucket: `other`. Reviewer noted this would be borderline `high` only if Antigravity ACP routinely sends permission
requests without content or locations before `tool_call`, which is not established; no security or data-loss impact.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `AcpDriver::on_request` pre-inserts a running `CallRef` that makes the first `start_tool` look repeated

Reviewer record `direct-agent-timing-backend/f1` (finding, log line 1); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3625-3630`.

- Reviewed commit: `3fc1d8c73f54a3559f3d4eb6d48d6d753c4516f9`
- Suggested bucket: `other` (borderline `high` only if Antigravity ACP routinely sends content-less permission requests
  before `tool_call`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/farhelm-supervisor/src/direct_agent/acp.rs` at commit `3fc1d8c73f54a3559f3d4eb6d48d6d753c4516f9`:

1. In `AcpDriver::on_request` (lines 3618-3633), when a permission request arrives for a fresh tool call
   (`running_call(&key)` is `None`) carrying neither `content` nor `locations`, line 3629 calls
   `self.remember_call(key, true)` without calling `self.start_tool` or emitting `DirectAgentOutput::ToolCallStarted`.
   (Commit `3fc1d8c7` moved `remember_call` out of the top of the arm into the `else` branch so the
   `content`/`locations` branch could call `start_tool` as a non-repeated start, but left the `else` branch inserting
   `CallRef { running: true, .. }` before any `ToolCallStarted` is emitted.)
2. When the agent later sends the first `tool_call` update for that tool (the flow pinned by
   `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:3096-3123`,
   `a_request_before_its_calls_start_names_the_call_the_start_joins`), `AcpDriver::start_tool` (lines 3883-3925)
   computes `let running = self.running_call(&key);` (`Some(id)`), sets `repeated = true`, and computes
   `started_at_ms: out.event_time.filter(|_| !repeated && outcome.is_none())` -> `None` (line 3902). Because no earlier
   `ToolCallStarted` was ever emitted, the tool enters the transcript undated (against `CONTRACT/direct-agents.md`
   `R-3WY57`).
3. If that first `tool_call` update already carries a terminal status (`outcome.is_some()`), line 3920 sets
   `finished_at_ms: out.event_time.filter(|_| repeated)` -> `Some(now)` even though the call was never reported running
   before being reported complete (against `crates/farhelm-proto/src/direct_agent/CONTRACT.md` `R-MG4R6`: "A tool first
   reported complete has neither `ToolCallStarted.started_at_ms` nor `ToolCallFinished.finished_at_ms`").

How to verify: In `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`
(`a_request_before_its_calls_start_names_the_call_the_start_joins`, lines 3096-3123), inspect the
`DirectAgentOutput::ToolCallStarted` emitted at line 3109 after the content-less permission request at line 3101: its
`started_at_ms` is `None` despite `agent.now` being live.

Fix: Distinguish a call ID reserved by a content-less permission request (no `ToolCallStarted` emitted yet) from a call
that has already emitted `ToolCallStarted` (for example, a flag on `CallRef`, respecting checkpoint format compatibility
under `R-AE47K`). When `start_tool` sees a reserved unstarted `CallRef`, treat `repeated` as `false` and mark it
started.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-timing-backend/f1` (finding), group `direct-agent-timing-backend`, findings log line 1
