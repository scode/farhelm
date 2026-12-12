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

## Follow-up through f677bd92

A large settings list can hide the discard count and the warning that discarded prompts might still run. Restoring
settings can disconnect the viewer again.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### The first snapshot after /clear can omit the discard count behind a large settings list

Reviewer `queue/q23`, log line 88, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1409-1415`

Reviewed 21123d0a545e5c3502fb3924dd0631ef3d02af7c, still at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR: If the new
conversation advertises enough choices, the immediate refresh can show neither the number of prompts discarded at the
agent nor their attachment count, even without an intervening connection loss.

Details: crates/farhelm-supervisor/src/direct_agent/acp.rs:1271-1297,1409-1415 repeats counts from a nonempty discard
during opening just before SessionMetaUpdated. runtime.rs:984-1001,1034-1036,1076-1079,1895-1903 replaces the transcript
and detaches viewers, so one still refreshing from the discard gets only the new snapshot. Its recent transcript is
selected backwards from the end and stops at the first event that will not fit (transcript.rs:408-449).
SessionMetaUpdated goes through fit_event unchanged even beyond the 128 KiB single event limit
(transcript.rs:40,159-166,214-217). A valid new opening reply can report more than 1 MiB of choices in under the 4 MiB
line limit (runtime.rs:557-568, checkpoint.rs:85, acp.rs:497-500,1405-1408,1738-1739,2774-2832, transcript.rs:55-59). Up
to 64 options each with 64 labels of 1 KiB allows over 4 MiB of labels in aggregate, well beyond the 1 MiB output bound
(crates/farhelm-proto/src/direct_agent.rs:46, grid.rs:416). No exotic IDs, duplicate modes or unbounded field needed.
Even an event between 1 and 2 MiB stays with the count in the live transcript (transcript.rs:43,316-329), while the
snapshot trims choices from its own metadata only, then stops at that oversized event and never visits the preceding
warning.

R-QHC43 CONTRACT/direct-agents.md:232-234 “Counts survive an immediate conversation switch within the same run of the
supervisor.” Supervisor direct_agent/CONTRACT.md R-BWGME:528-531, R-ZE9PQ:605-608, R-PS4ZX:324 “A single event is cut to
fit its own bound.” Fix/check: omit redundant metadata changes from the snapshot transcript when the current state
already carries them, or bound these events and reserve room for counts.

Check the first snapshot with large choices after a discard during opening.

Bucket other, confirmed source path for a large valid settings list, no claim a specific installed agent emits that
volume. This concerns the newly carried count, with pre-existing event fitting. Distinct from q3 (live re-adoption) and
restore:r18 (unsendable snapshot).

possible_cover ordinary bounded history, but no subsequent output here and the count is promised on this immediate
switch. proposed_drop false. The intervening layers runtime.rs:583-590, acp.rs:2194-2215 and driver.rs:181-193 impose no
smaller total size. runtime/tests.rs:1277-1283,1319-1336 checks both the count and absence of an omission marker on the
first successful snapshot with the small response at 1269-1275. The same cutoff also hides the separately repeated
discarded-prompts-may-still-go warning at runtime.rs:994-1001 before the metadata when a single adoption replays this
opening (R-650Q4, supervisor direct_agent/CONTRACT.md:351-354). Unlike q4 this needs no second disconnect. The missing
warning can affect whether the user sends again, though duplicate action would require a further user decision. No claim
of automatic second delivery. Fourth discovery synthesis: clear:l32 matches the one-reconnect warning consequence here,
count together with q23. The count-only case needs no rollback. During rollback runtime/tests.rs:1391-1449 and
acp.rs:1059-1073,1433-1434 establish that the prompt can follow the metadata, reaching a viewer in the retained suffix
despite the warning being absent.

R-650Q4 supervisor direct_agent/CONTRACT.md:351-354 explicitly requires that warning. clear:l33 involves a later live
event terminating the attachment via service/direct_stream.rs:174-179, not this snapshot. send:s35 concerns repeating
keyboard input and cancellation under GUI direct_agent/INTERNALS.md:125-126 R-DBDAA, with no dependence on a snapshot or
opening. No change to priority, possible_cover or proposed_drop false.

### A single reconnect can hide the warning that discarded work may still run behind fresh settings

Reviewer `clear/l32`, log line 105, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location —
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:873-877 and acp.rs:1281-1284 (clear), runtime.rs:883-899,994-1001 (queue follow-up)`

Reviewed commit 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f, affected follow-up 21123d0a545e5c3502fb3924dd0631ef3d02af7c,
checked at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR: After losing the host connection a viewer can see a prompt
run despite a discard and get no warning that discarded work may still go.

Details: crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1391-1449 establishes the intended boundary: a
checkpoint holds a prompt during an opening, another clear discards it before a disconnect, and replay releases that
prompt. runtime.rs:2191-2210 replaces the viewers, :883-899 and :994-1001 reissue the required warning before :1034-1036
applies the opening's events. acp.rs:1409-1415 emits full metadata after that warning, then :1433-1434,1059-1073
releases work. transcript.rs:155-166,214-217 does not shrink SessionMetaUpdated. Its retained 64 options of up to 64
choices with labels up to 1024 bytes (acp.rs:2774-2820, transcript.rs:55-59) can exceed the 1 MiB output limit while
within checkpoint.rs:85's 4 MiB input line bound. transcript.rs:412-449 shrinks the state but stops at the first
nonfitting event, excluding the warning. runtime.rs:1895-1903 discards the live batch on reset. A viewer first
reattaching after replay can see the prompt and no warning.

R-650Q4 direct_agent/CONTRACT.md:351-354 requires “warn that waiting prompts may still go and to check before clearing
again”. R-ZE9PQ:605-608 allows fitting metadata, not removing that warning without delivering it. Reserve room in the
fresh snapshot for this warning and skip redundant metadata already represented by snapshot state.

Check runtime/tests.rs:1397 with a large advertised list.

Bucket other for missing diagnostic under large metadata.

Confidence confirmed from source under those conditions, no observed vendor behavior. This does not cause the rollback
itself.

possible_cover queue q23 same fitting mechanism, group together as another consequence, not a second count defect.
Unlike q4 no second disconnect, unlike l16 this warning is reissued. No desktop loss of work established. proposed_drop
false.

### Applying carried settings can disconnect a viewer that just reattached after /clear

Reviewer `clear/l33`, log line 108, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1277-1303,1627-1633,1667-1687`

Reviewed commit 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f, checked at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR: A
viewer can successfully reconnect to a freshly cleared session and then be disconnected again just because the agent
confirmed a setting.

Details: crates/farhelm-supervisor/src/direct_agent/acp.rs:1397-1434 installs the new full configuration, resets viewers
and starts the new clear setup. A viewer may reattach between responses since :2490-2498 reports Ready,
runtime.rs:1765-1779 takes a snapshot and transcript.rs:412-449 trims choices and omits events that do not fit. On a
subsequent mode or carried setting confirmation acp.rs:1805-1811,1844-1865 emits all metadata again even on an empty
successful reply. No new reset, so runtime.rs:1076-1079,1878-1905 publishes that event live.
transcript.rs:155-166,214-217 leaves metadata untouched. Per-list limits (acp.rs:2774-2821, transcript.rs:55-59) allow
64 options with 64 choices each, so names averaging 300 ordinary bytes alone exceed 1 MiB while the corresponding reply
can stay under checkpoint.rs:85's 4 MiB input line ceiling. crates/farhelm-proto/src/direct_agent.rs:498-502 rejects
this event and crates/farhelm-supervisor/src/service/direct_stream.rs:137-166,174-179 terminates the attachment.

R-7KWMV crates/farhelm-proto/src/direct_agent/CONTRACT.md:42,149-155 sets the output bound, supervisor
direct_agent/CONTRACT.md:321-324 R-PS4ZX requires fitting individual events. Apply a byte-bounded display projection to
live metadata as well as snapshot state, leaving carry selection independent.

Check a reattachment before a delayed Guarded confirmation.

Bucket other, confidence confirmed from source conditional on a large configuration and timing. Agent frequency unknown,
recovery by another attach possible. The general event sizing flaw predates this patch, which adds this automatic
post-reset path. Unlike q23 this fails a live event, unlike restore r18 the snapshot itself fits.

possible_cover none, proposed_drop false.
