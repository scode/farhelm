# Unbounded metadata, plan, and tool-call path fields allow live direct-agent events over 1 MiB to detach viewers

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

When a directly integrated agent advertises large session metadata (many configuration options or choices) or emits a
tool call with many long file paths, Farhelm broadcasts a live event over the 1 MiB stream frame limit, immediately
detaching every attached viewer with an encoding error and hiding earlier transcript history from newly attaching
viewers.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Unbounded SessionMetaUpdated size (quadratic configOptions * choices) can exceed 1 MiB and detach every live viewer on metadata updates

Reviewer record `g13/f6` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:1948 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: other (robustness/availability: detaches
viewers on every live SessionMetaUpdated event if an agent advertises >1 MiB of configOptions/modes/commands, and bloats
unsheddable driver checkpoint state) Confidence: confirmed

TLDR: If an ACP agent advertises large session metadata (for example many configuration options and choices within the
64x64 list cap), Farhelm emits a live `SessionMetaUpdated` event larger than the 1 MiB stream frame limit, which fails
encoding and disconnects every attached viewer whenever modes, commands, or options change.

Details:

- `crates/farhelm-supervisor/src/direct_agent/acp.rs:1948-2010` (`config_options` and `collect_choices`): allows up to
  `MAX_KEPT_LIST` (64) `ConfigOption` entries each holding up to `MAX_KEPT_LIST` (64) `ConfigChoice` entries (4,096
  choices total), with each choice `id` up to `DIRECT_AGENT_MAX_ID_BYTES` (256 bytes) and `name` up to `MAX_KEPT_LABEL`
  (1024 bytes), alongside 64 modes and 64 commands, with no total byte budget on `SessionMeta`.
- A single `session/new` response or `config_option_update` line (up to `MAX_PARTIAL` = 4 MiB) can populate
  `self.state.meta` to > 1 MiB (up to ~4 MiB of JSON; even plain ASCII 64x64 choices easily exceeds 1 MiB).
- Every metadata change (`opened()` at `acp.rs:731`, `SetMode` at `acp.rs:1104`, `SetConfig` at `acp.rs:1154`,
  `available_commands_update` at `acp.rs:1335`, `current_mode_update` at `acp.rs:1344`, `config_option_update` at
  `acp.rs:1352`) emits `DirectAgentOutput::SessionMetaUpdated(self.state.meta.clone())`.
- `crates/farhelm-supervisor/src/direct_agent/transcript.rs:214-216` (`fit_event`) leaves `SessionMetaUpdated` untouched
  (`other => vec![other]`), assuming the driver already bounded its encoded size within `MAX_EVENT_BYTES` (128 KiB) /
  `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` (1 MiB).
- When `DirectSender::send()` (`service/direct_stream.rs:176-180`) calls `message.encode()`,
  `DirectAgentOutput::encode()` (`farhelm-proto/src/direct_agent.rs:450`) returns `Err(DirectAgentError::TooLarge)` (> 1
  MiB), which terminates the attachment with `ForwarderEnd::StreamFailed`. By contrast, `transcript::snapshot()` trims
  `state.meta`, so reconnecting succeeds until the next mode/config/command update detaches the viewer again.
- Additionally, `AcpState.meta` sits in the checkpoint's `driver` JSON which `checkpoint::encode_v1` never sheds (only
  `set_aside` and `transcript` are shed), so a ~4 MiB `SessionMeta` combined with `stdout_partial` (4 MiB),
  `stderr_partial` (4 MiB), and `intents` (2 MiB) can push checkpoints past `CHECKPOINT_BUDGET` (12 MiB) toward
  `MAX_CHECKPOINT` (16 MiB, R-PS4ZX).
- Violated rules: `crates/farhelm-proto/src/direct_agent/CONTRACT.md` R-7KWMV (output message <= 1 MiB),
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-PS4ZX (compact checkpoints).
- How to verify: in `acp/tests.rs`, pass a `configOptions` array with 64 options of 64 choices each having 300-byte
  names (total ~1.3 MiB, well under `MAX_PARTIAL`), and assert
  `DirectAgentOutput::SessionMetaUpdated(driver.view().meta).encode()` fails with `DirectAgentError::TooLarge`.
- Fix: enforce a byte budget on `SessionMeta` (e.g., matching or staying well below `MAX_EVENT_BYTES` = 128 KiB or
  `DIRECT_AGENT_MAX_OUTPUT_MESSAGE / 4`) when building/updating `config_options`, `modes`, and `commands` in `acp.rs`
  (and trim `SessionMetaUpdated` in `fit_event` as defense-in-depth, or validate `meta` size in `AcpDriver::restore()`).

possible_cover: none proposed_drop: none

### fit_event leaves SessionMetaUpdated, PlanUpdated, and ToolCall locations/diff-paths unbounded, allowing live events over 1 MiB to detach viewers

Reviewer record `g14/l4` (finding); location: crates/farhelm-supervisor/src/direct_agent/transcript.rs:102-240,425-439;
crates/farhelm-supervisor/src/direct_agent/runtime.rs:826-832;
crates/farhelm-supervisor/src/service/direct_stream.rs:175-180 (commit e527fe255).

Revised to use exact repo file line numbers (previous record used patch line offsets).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: When an agent advertises large session metadata (many configuration options/choices) or emits a tool call with
many long file paths, Farhelm broadcasts a live event that exceeds the 1 MiB stream frame limit, immediately detaching
every attached viewer with a stream encoding error and hiding earlier transcript history from newly attaching viewers.
**Details**:

- `crates/farhelm-supervisor/src/direct_agent/transcript.rs` defines `MAX_EVENT_BYTES = 128 * 1024` and `fit_event()`
  (`transcript.rs:159-220`) to ensure every event pushed to `Transcript` and broadcast to viewers fits `MAX_EVENT_BYTES`
  and `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` (1 MiB, `farhelm-proto/src/direct_agent.rs:46`).
- However, `fit_event()` only splits/clamps `AssistantTextDelta`, `ThoughtDelta`, `UserPrompt` (`text` only), `Notice`,
  and the `old_text`/`new_text`/`Text` fields of `ToolCallStarted`/`ToolCallUpdated`/`ToolCallFinished` (`shrink_body`,
  lines 223-240). It falls through to `other => vec![other]` for `SessionMetaUpdated`, `PlanUpdated`, and
  `PermissionRequested`, and `shrink_body()` does not bound `ToolCall*` `locations` or `ToolBody::Diff.path`.
- Concrete routes to exceed both `MAX_EVENT_BYTES` (128 KiB) and `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` (1 MiB):
  1. `SessionMetaUpdated`: `acp.rs:1948-2007` allows up to `MAX_KEPT_LIST` (64) `ConfigOption`s × `MAX_KEPT_LIST` (64)
     `ConfigChoice`s = 4,096 choices, each with an `id` up to 256 bytes and `name` up to `MAX_KEPT_LABEL` (1,024 bytes;
     up to 6,144 bytes JSON-escaped for control characters), plus 64 modes and 64 commands. Even a single ~1.1 MiB
     `config_option_update` stdout line (well within `MAX_PARTIAL` = 4 MiB) produces a `SessionMetaUpdated` > 1 MiB.
     Every `opened`, `SetMode`, `SetConfig`, `available_commands_update`, `current_mode_update`, and
     `config_option_update` in `acp.rs` emits `DirectAgentOutput::SessionMetaUpdated(self.state.meta.clone())` through
     `Core::emit` (`runtime.rs:826-832`) -> `fit_event`.
  2. `ToolCallStarted` / `ToolCallUpdated`: `fit_locations` and `fit_body` (`transcript.rs:102-153`) keep up to 64
     locations and 64 `Diff` parts, each with `path` up to `DIRECT_AGENT_MAX_PATH_BYTES` (4,096 bytes) without rejecting
     control characters (`wire_path`, line 96, only rejects `\0`, matching `check_path` in
     `farhelm-proto/src/direct_agent.rs:782`). 64 locations × 4 KiB is 256 KiB plain ASCII (> `MAX_EVENT_BYTES`) and up
     to 1.5 MiB JSON-escaped; combined with 64 `Diff` paths it easily exceeds 1 MiB.
- Failure consequences:
  - Live viewers: `DirectSender::send` (`service/direct_stream.rs:175-180`) calls `message.encode()`, which runs
    `check_len(bytes.len(), DIRECT_AGENT_MAX_OUTPUT_MESSAGE)` (`farhelm-proto/src/direct_agent.rs:450`) and fails with
    `DirectAgentError::TooLarge`, immediately detaching every viewer with
    `ForwarderEnd::StreamFailed("a direct-agent message could not be encoded: ...")`.
  - Newly attaching viewers: `snapshot()` (`transcript.rs:429-439`) iterates `transcript.events().rev()` and `break`s on
    the first event with `used + len > limit`, so an oversized `SessionMetaUpdated` or `ToolCall*` at the tail of
    `transcript` truncates the entire snapshot transcript to empty.
  - Checkpoint restore: `checkpoint::restore_events` (`checkpoint.rs:421`) drops any restored event with
    `encoded_len(&part) > MAX_EVENT_BYTES` (even `PlanUpdated` or `PermissionRequested` between 128 KiB and 1 MiB),
    silently losing events that were accepted live.
- Violated contracts: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-PS4ZX ("A single event is cut to fit
  its own bound"), `crates/farhelm-proto/src/direct_agent/CONTRACT.md` R-7KWMV (output messages <= 1 MiB), R-ZE9PQ.
- How to verify: Pass a `SessionMeta` with 64 config options × 64 choices × 300-byte names wrapped in
  `DirectAgentOutput::SessionMetaUpdated` to `fit_event()`, and call `.encode()` on the result; it returns
  `Err(DirectAgentError::TooLarge { .. })`.
- Fix: Apply the same progressive trimming `snapshot()` uses to `DirectAgentOutput::SessionMetaUpdated` (and
  `PlanUpdated`) inside `fit_event()`, trim `locations` and `ToolBody` entries in `fit_event()` until
  `encoded_len <= MAX_EVENT_BYTES` (or `<= DIRECT_AGENT_MAX_OUTPUT_MESSAGE` for `PermissionRequested`, aligning
  `restore_events` with the same bound), and add a test asserting `fit_event` output always satisfies
  `encoded_len <= MAX_EVENT_BYTES` and `.encode().is_ok()`. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g13/f6` (finding, duplicate), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 11
- `g14/l4` (finding, verified), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 16
