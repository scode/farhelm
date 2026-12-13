# ACP driver has wire-parsing, effort-ordering, session-ID, and restore-validation bugs

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

In the supervisor's ACP driver: effort is resolved against pre-model config options instead of after setting the model;
brittle `null` handling in JSON-RPC parsing can silently drop capabilities, session metadata, or responses; `sessionId`
accepts missing/empty values on `session/new` (its size is now bounded); and checkpoint restore misses overflow and ID
validation on internal counters and open tool calls.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### AcpDriver::opened accepts a missing, empty or control-character sessionId on session/new

Narrowed by `plans/queue/agent-launch-and-mode.md` PR 04 (bookmark `plan/agent-launch-and-mode/04-pending-limits`). The
size half is fixed: an opening `sessionId` longer than 128 bytes now fails the start before anything is sent, and a run
saved by an older build with a longer ID is restored as readable but takes no further prompt, cancel, mode or setting
(R-A6JEC). Refusing such a saved ID at restore, as the reviewer's fix proposes, is ruled out by that plan's Decision of
2026-12-12, which keeps old saved sessions readable. What remains is consequence 2 below (a missing or empty ID on
`session/new` leaves the run Ready with `sessionId: null` or `""`) and control characters in an opening ID, which only
`/clear`'s capture checks.

Reviewer record `g13/f5` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:719 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: other (robustness/protocol validation:
wedges one session if an agent returns an overlong or missing sessionId, and skips restore validation on a restored
checkpoint's session_id) Confidence: confirmed

TLDR: If an ACP agent returns an oversized or missing sessionId when opening a session, Farhelm accepts it instead of
failing the session start cleanly—causing subsequent protocol messages to exceed the host's input limit (wedging the
session and breaking checkpoint restore) or to be sent with `sessionId: null`.

Details:

- `crates/farhelm-supervisor/src/direct_agent/acp.rs:1178-1188` documents the driver's invariant that every agent-chosen
  identifier echoed in outbound messages is bounded (`fits_agent_id`, `DIRECT_AGENT_MAX_ID_BYTES = 256`, no control
  characters) so no outbound message can exceed `agent_host::protocol::MAX_INPUT` (1 MiB) or blow the checkpoint budget
  (R-PS4ZX).
- However, `AcpDriver::opened()` (`acp.rs:719-725`) stores `result.session_id` verbatim without checking length,
  emptiness, or control characters:
  ```rust
  if let Some(id) = result.session_id {
      self.state.session_id = Some(id);
  } else if self.state.session_id.is_none() {
      self.state.session_id = plan.conversation.clone();
  }
  ```
- Consequences:
  1. **Overlong `session_id` (up to `MAX_PARTIAL` = 4 MiB)**: Every subsequent outbound RPC (`session/set_mode`,
     `session/set_config_option`, `session/prompt`, `session/cancel`) embeds `"sessionId": self.session_id()`
     (`acp.rs:561-566`). If `session_id` exceeds `MAX_INPUT` (1 MiB, `crates/agent-host/src/protocol.rs:74`), the agent
     host refuses every outbound message (`runtime.rs:732`), and any checkpoint written holding that pending intent
     fails `checkpoint::decode_v1` (`checkpoint.rs:332`: `bytes.len() > agent_host::protocol::MAX_INPUT`), rendering the
     host permanently unreadable on reload (R-HADPJ).
  2. **Missing/empty `session_id` on `session/new`**: When `plan.conversation` is `None` and `session/new` omits
     `sessionId` (or returns `""`), `opened()` does not fail the start; the driver enters `Phase::Ready` with
     `session_id: None` (sending `"sessionId": null` in every RPC) or `Some("")`.
  3. **`AcpDriver::restore()` (`acp.rs:460-550`)** does not validate `state.session_id` (nor string lengths in
     `state.requests` / `state.startup`), so a corrupt/hostile checkpoint with an oversized `session_id` passes
     `restore()` despite R-HADPJ ("Restored blobs are untrusted").
- How to verify: in `acp/tests.rs`, answer `session/new` with `{"sessionId": "a".repeat(2 * 1024 * 1024)}` or `{}` and
  observe `opened()` transitions to `Phase::Ready` without failing.
- Fix: validate `result.session_id` in `opened()` (reject empty or overlong/control-char IDs — or enforce
  `fits_agent_id` / the conversation-id bound — and fail `Call::NewSession` if no valid `sessionId` was returned), and
  enforce the same bound on `state.session_id` in `AcpDriver::restore()`.

possible_cover: none proposed_drop: none

### AcpDriver::restore misses overflow and ID validation on next_id/next_turn/next_permission and open_tools

Reviewer record `g13/f7` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:460 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: other (untrusted checkpoint hardening under
R-HADPJ; exploiting it requires a corrupted or same-account tampered agent-host checkpoint, which is inside the
Unix-account security boundary of R-0T985) Confidence: confirmed

TLDR: Restoring a corrupted or malformed direct-agent checkpoint can pass validation and later panic in debug builds (on
counter overflow) or disconnect viewers when a turn ends (on an invalid tool-call ID).

Details:

- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-HADPJ requires: "Restored blobs are untrusted (R-N3SAM,
  R-VTYRT, R-4QTDA): a malformed, truncated or hostile blob is refused without a panic". `checkpoint.rs:357` explicitly
  guards against `u64::MAX` overflow in `intents` with `checked_add`, and `acp.rs:460-550` (`AcpDriver::restore`)
  explicitly validates restored driver state as untrusted.
- However, `AcpDriver::restore()` misses two checks:
  1. **Unchecked `u64` counter increments**: `state.next_id`, `state.next_turn`, and `state.next_permission` are never
     checked against `u64::MAX`, and the driver increments them with plain `+= 1` at `acp.rs:555` (`request`),
     `acp.rs:918` (`send_prompt`), and `acp.rs:1268` (`on_request`). A checkpoint containing `u64::MAX` for any of these
     passes `restore()` and panics on the next RPC/turn/permission in debug builds (or wraps to 0 and collides with
     existing IDs in release builds).
  2. **Unvalidated `open_tools` IDs**: `acp.rs:479` checks `state.open_tools.len() <= MAX_OPEN_TOOLS`, but does not
     check that each tool-call ID is valid under `DirectAgentOutput` (`check_id`: non-empty, <= 256 bytes, no control
     characters). If a restored checkpoint holds an invalid ID (e.g. `""` or containing `\n`), `end_turn`
     (`acp.rs:963-969`) emits `DirectAgentOutput::ToolCallFinished { id, .. }`, which fails
     `DirectAgentOutput::encode()` in `service/direct_stream.rs:176` and disconnects attached viewers.
  3. (Minor) `state.unhandled` strings and string fields inside `state.requests` / `state.startup` are not
     length-bounded on restore.
- How to verify: in `checkpoint/tests.rs` (`a_hostile_driver_state_is_refused`), set `driver["next_id"] = u64::MAX` or
  `driver["open_tools"] = [""]` and observe `restore_driver` returns `Ok`, followed by overflow panic on next
  `request()` or invalid `ToolCallFinished` on `end_turn`.
- Fix: validate `open_tools` entries with `fits_agent_id` + `!id.is_empty()` in `AcpDriver::restore()` (or filter/reject
  invalid ones), and use `wrapping_add(1)` or reject near-`u64::MAX` counter values on restore (plus bound
  `unhandled`/request/startup strings).

possible_cover: none proposed_drop: none

### AcpDriver::opened resolves plan.effort against pre-model configOptions instead of after SetConfig(model) updates them

Reviewer record `g13/f10` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:756 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: other (launch-option correctness: requested
reasoning effort is skipped or falsely warned unavailable when the agent's initial default model has different effort
options or current value than the requested model) Confidence: confirmed

TLDR: When launching Antigravity (ACP) with both a model and a reasoning effort chosen, Farhelm checks whether the
effort is available before switching to the chosen model. If the agent's previous default model does not support that
effort (for example, switching from an Orchestrator or Carbon model to Neon/Hydrogen with `xhigh`), Farhelm warns that
the effort is unavailable and drops it even though the chosen model supports it; and if the old model already happened
to be on that effort and switching models resets effort to the new model's default, Farhelm never reapplies the
requested effort.

Details:

- `crates/farhelm-supervisor/src/direct_agent/acp.rs:756-778` (`AcpDriver::opened`) iterates over
  `[(&plan.model, ConfigCategory::Model, "model"), (&plan.effort, ConfigCategory::Effort, "effort")]` upfront against
  `self.state.meta` from `session/new` / `session/resume` / `session/load`, pushing `StartupStep::SetConfig` entries
  before any `session/set_config_option` RPC has run.
- ACP's `session/set_config_option` response returns the full updated `configOptions` array (`acp.rs:1138-1141`),
  specifically because changing one option (such as `model`) can change other options' available choices, option IDs, or
  current values (`thought_level`). `CONTRACT/harness-antigravity.md` R-MM2GQ and R-GSEYX explicitly document that
  Antigravity's models differ in supported effort levels (Orchestrator models take no effort; Carbon takes
  low/medium/high; Neon/Hydrogen also take `xhigh`).
- Concrete failure routes:
  1. **False refusal / dropped effort**: The agent opens on a default model that lacks `thought_level` or lacks `xhigh`
     (e.g. Carbon or an Orchestrator model). User launches with `model: gemini-4-neon, effort: xhigh`. `opened()` runs
     `find_choice` for `effort` before `SetConfig(model)` executes, gets `None`, emits a warning
     (`"the agent does not offer effort xhigh; it keeps its own"`), and never sends `session/set_config_option` for
     effort even after `SetConfig(model)` returns updated `configOptions` offering `xhigh`.
  2. **Lost effort on model-change reset**: The agent opens on model A with `thought_level` already set to `high`. User
     launches with `model: B, effort: high`. `opened()` sees `current == true` for effort and omits
     `StartupStep::SetConfig` for effort. `SetConfig(model: B)` runs and returns `configOptions` with `thought_level`
     reset to `medium`; `plan.effort` is never applied.
- Violated rules: `CONTRACT/harness-antigravity.md` R-GXK7M (applies chosen models and efforts over the protocol),
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-A6JEC (mode, model and effort apply before the first turn).
- How to verify: in `acp/tests.rs`, open a session whose initial `configOptions` has model `carbon` with efforts
  `[low, medium, high]` and whose `session/set_config_option(model, neon)` reply returns `configOptions` with efforts
  `[low, medium, high, xhigh]`, launching with `model: Some("neon"), effort: Some("xhigh")`; observe `opened()` warns
  that `xhigh` is not offered and never sets effort.
- Fix: defer resolving `plan.effort` (e.g. via a startup step such as `StartupStep::ApplyEffort` or resolving each
  category against the latest `self.state.meta` in `next_startup_step` after the preceding `SetConfig` response updates
  `self.state.meta.config_options`, keeping backward compatibility for checkpoint format 1 per R-AE47K).

possible_cover: none proposed_drop: none

### Brittle null handling in ACP wire parsing (parse() unwrap_or_default and error: null check) silently drops capabilities, session metadata, or whole responses

Reviewer record `g13/f11` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:347 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: other (protocol interop robustness: fails or
silently strips capabilities/metadata/updates if an ACP agent serializes absent optional fields as JSON null)
Confidence: confirmed

TLDR: If an ACP agent serializes optional fields as JSON `null` (for example `"sessionCapabilities": null` alongside
`"loadSession": true`, or `"error": null` alongside `"result"`), Farhelm silently drops the entire parsed payload or
treats a successful RPC reply as an error—breaking conversation capture/Restart or failing session startup.

Details:

- `crates/farhelm-supervisor/src/direct_agent/acp.rs:1773-1775`: `parse<T>(value)` runs
  `serde_json::from_value(value).unwrap_or_default()`, discarding the entire struct if any single field fails to
  deserialize.
- In Serde, `#[serde(default)]` applies only to _omitted_ keys, never to explicit JSON `null` values on non-`Option`
  fields. Although `acp.rs:1025` explicitly anticipates explicit `null` for `sessionCapabilities.resume`
  (`.is_some_and(|value| !value.is_null())`), sibling fields on the same incoming wire structs are non-`Option`:
  - `InitializeResult.agent_capabilities: AgentCapabilities`, `AgentCapabilities.load_session: bool`, and
    `AgentCapabilities.session_capabilities: SessionCapabilities` (`acp.rs:349-358`): a response containing
    `{"agentCapabilities":{"loadSession":true,"sessionCapabilities":null}}` fails `serde_json::from_value`, so `parse()`
    returns `InitializeResult::default()`, silently flipping `load_session` to `false` and `continues_none` to `true`
    (suppressing capture and withdrawing Restart per R-A6JEC / R-K32D7). Likewise `"loadSession": null` wipes
    `sessionCapabilities.resume`.
  - `ModeState.available_modes: Vec<AcpMode>` (`acp.rs:378`) and `PermissionParams.tool_call: ToolCallFields` /
    `options: Vec<AcpPermissionOption>` (`acp.rs:417-418`): an explicit `null` (or unexpected scalar type in a single
    nested field such as `locations[].line`) causes `parse()` to discard the entire `SessionResult`, `ToolCallFields`,
    or `PermissionParams` (turning a permission request into `options: []` and cancelling it as "offered no choice").
- Additionally, `acp.rs:1505-1513` (`on_line`) checks `(_, Some(error))` on `message.get("error")` without checking
  `!error.is_null()`. If an agent emits `{"jsonrpc":"2.0","id":0,"result":{...},"error":null}` (non-standard JSON-RPC
  2.0, but common in serializers without `skip_serializing_if`), Farhelm treats the successful reply as
  `Err("an error without a message")` and fails the RPC.
- How to verify: in `acp/tests.rs`, answer `initialize` with
  `{"agentCapabilities":{"loadSession":true,"sessionCapabilities":null}}` and observe
  `driver.view().continues_no_conversation == true`; or answer `initialize` with `{"result":{},"error":null}` and
  observe `Phase::Failed` with "an error without a message".
- Fix: make optional nested fields on `InitializeResult`/`AgentCapabilities`/`ModeState`/`PermissionParams`
  `Option<...>` (or use a custom `deserialize_null_default` helper) so an explicit `null` falls back per-field instead
  of zeroing the entire struct, and guard the response error arm in `on_line` with
  `(_, Some(error)) if !error.is_null()`.

possible_cover: none proposed_drop: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g13/f5` (finding, verified), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 10
- `g13/f7` (finding, verified), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 12
- `g13/f10` (finding, verified), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 19
- `g13/f11` (finding, verified), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 20
