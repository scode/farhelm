# Dropped >4 MiB agent stdout tool-call message leaves follow-up permission requests approvable

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd

## TLDR

When an agent sends a tool-call message larger than 4 MiB (such as a whole-file diff of a 2+ MiB file), Farhelm drops
the line with a transcript warning without telling the protocol driver, so the permission prompt right after it can show
only a title or outdated details and still let you click Allow.

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Independent drop check (`DR5`): `DISAGREE` on dropping under `plans/queue/direct-agent-clear-recovery.md` PR 02. Only
the Turn 3 `session/load` >4 MiB `Phase::Opening` wedge sub-part is covered by `direct-agent-clear-recovery.md` PR 02
(`trailing-clear-oversize-reply.md`); the primary `highest` >4 MiB `tool_call`/`tool_call_update` permission-request
route (especially a dropped initial `tool_call` that never created a `CallRef`) remains uncovered and is recorded here.

### Dropped >4 MiB agent stdout message (e.g. whole-file tool_call diff) never notifies driver, letting follow-up permission request approve with empty or stale details

Reviewer record `perm-whole-action/f3` (finding, log line 19); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:811`.

Revision (Turn 3): added cross-group verification for `perm-replay-restart` Q1 confirming the same missing driver
notification on >4 MiB stdout drops also wedges `Phase::Opening` with `set_aside` held if a `session/load` JSON-RPC
response line exceeds 4 MiB. Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd (confirmed unchanged at HEAD
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: highest (security: on a live, healthy session with no
restart or gap, an ordinary ACP agent editing a >2 MiB file sends a whole-file `tool_call` exceeding `MAX_PARTIAL` (4
MiB); `runtime.rs` drops that line without telling `AcpDriver`, so the agent's immediately following
`session/request_permission` referencing `toolCallId` is treated as a fresh empty call or merged against stale earlier
details and presented with an Allow button while the diff and paths are completely absent, violating R-N40W8 and
R-2G0T3) Confidence: confirmed (direct source inspection of `runtime.rs:810-820`, `checkpoint.rs:103`, and
`acp.rs:2599-2675` at both `a841ca62` and `ed4d8a9e`) proposed_drop: none possible_cover: none Caveats: Triggered
whenever an ACP agent sends a `tool_call` or `tool_call_update` line longer than `MAX_PARTIAL` (4 MiB)—which happens
naturally for a whole-file diff on a ~2+ MiB file (both `oldText` and `newText` serialized in one JSON line)—followed by
a `session/request_permission` referencing that `toolCallId` without repeating the full `content`/`locations`. TLDR:
When an ACP agent sends a tool-call message larger than 4 MiB (such as a whole-file diff of a 2+ MiB file), the runtime
drops the message with a transcript warning but never notifies the protocol driver. The permission request that
immediately follows can then appear in the ask bar with only a short title (no diff or paths) or outdated details from
an earlier update, and still let the user click Allow. Details: In
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:810-824` (`MAX_PARTIAL = 4 * 1024 * 1024` in
`checkpoint.rs:103`), when a stdout line from the agent exceeds 4 MiB,
`self.stdout.feed(piece, MAX_PARTIAL, &mut overlong, true)` discards the line and `Core::on_stdout` only emits a
`NoticeKind::Warning` (`"ignored a message from the agent longer than 4 MiB"`). It calls no hook on `self.driver`.

In ACP, agents commonly emit `session/update` (`tool_call` or `tool_call_update`) carrying the whole file's `oldText`
and `newText`, followed by `session/request_permission` carrying only
`{"toolCall": {"toolCallId": "t1", "title": "Edit big.json"}}` (relying on the client to have received `t1`'s details
from `tool_call`, which is the exact mechanism `a841ca62` built `CallRef::action` for).

- If the dropped >4 MiB line was `tool_call` for `t1`, `AcpDriver` never records `t1`. When `session/request_permission`
  arrives for `t1`, `running_call("t1")` is `None`, so `AcpDriver` (`acp.rs:2655-2675`) merges against
  `CallAction::default()`, shows only `"Edit big.json"` with empty `locations` and empty `body`, and allows the user to
  approve the unseen edit.
- If the dropped >4 MiB line was `tool_call_update` for an already-running `t1` that previously had benign details, `t1`
  keeps its stale `CallRef::action` and a follow-up `session/request_permission` shows the old benign details and allows
  approving the unseen >4 MiB update.
- Cross-group note (`perm-replay-restart`): because `Core::on_stdout` drops any >4 MiB line without notifying
  `self.driver` and neither `Core` nor `AcpDriver` has an RPC timeout on `Phase::Opening` / `Call::LoadSession`, a >4
  MiB `session/load` JSON-RPC response line itself is dropped silently, leaving `Phase::Opening` wedged with
  `Core::set_aside` (`runtime.rs:1323-1344`) held indefinitely until the agent ends or is stopped/replaced.

How to verify: In `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs`, send a `tool_call` JSON line for `t1`
whose diff makes the line > 4 MiB (`MAX_PARTIAL + 1`), then send `session/request_permission` for `t1` with
`{"toolCallId": "t1", "title": "Edit big.json"}`: observe the permission request is held and shown to viewers with empty
`locations` and empty `body` instead of answered cancelled.

Fix: Notify the driver when an overlong stdout line is dropped (e.g., `driver.on_overlong_line(now_ms, &mut out)`), and
treat a dropped agent stdout message like an output gap: fail startup phases (including `Phase::Opening`, which triggers
`abandon_load` -> `Rehydrate::Failed` and restores `set_aside`), clear `call.action` on running calls, and refuse
(cancel with a warning) any subsequent `session/request_permission` in the affected turn whose `toolCallId` was not
freshly started by a `tool_call` received _after_ the dropped line.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-whole-action/f3` (finding), group `perm-whole-action`, findings log line 19
