# Direct-agent permission ask bar truncates long titles and drops updated tool-call diffs and paths

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

When a directly integrated agent asks for permission to run a command or edit a file, Farhelm can hide part of what you
are approving: titles over 1,024 bytes are cut off with an ellipsis, and when the permission request itself carries
updated diffs, command content, or file paths for a previously announced tool call (or carries file paths without a
content array), those details are dropped. Bucket has mild uncertainty depending on whether real agents send >1,024-byte
titles or late details.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Permission ask bar truncates long titles at 1024 bytes and drops updated tool-call content/locations from session/request_permission

Reviewer record `g13/l2` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:1246 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: highest (consent-prompt integrity: R-N40W8
promises the permission ask bar shows the exact command, path or diff untruncated; per review_feedback_queue/AGENTS.md
'Priority buckets', a destructive confirmation/permission prompt hiding part of what the user agrees to keeps highest;
note uncertainty if a real agent never places a >1024-byte command in toolCall.title or omits details in initial
tool_call before session/request_permission) Confidence: confirmed (for both title truncation and dropped toolCall
updates in source; rawInput usage by real agy acp is unverified and noted separately)

TLDR: When a directly integrated agent asks for permission to run a command or edit a file, Farhelm can hide part of
what the user is approving: permission titles longer than 1024 bytes are cut off with an ellipsis, and when the
permission request itself carries the diff, command content, or file paths for a tool call that was already announced
(or carries file paths without a content array), those details are dropped and never appear in the ask bar.

Details:

- `CONTRACT/direct-agents.md` R-N40W8 requires: "A pending permission request is pinned in an ask bar above the prompt
  editor, showing the exact command, path or diff untruncated and the agent's options".
- `crates/farhelm-proto/src/direct_agent.rs:310` documents `PermissionRequest::title` as "What the agent wants to do,
  untruncated (a command, a path), for the ask bar", and `PermissionRequest::validate()` (`direct_agent.rs:547-561`)
  deliberately does NOT apply `check_label` to `title`.
- **Defect 1 (title truncation at 1024 bytes)**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:1246-1249` applies
  `clamp_label` (`transcript.rs:76-78`, `MAX_KEPT_LABEL = 1024`) to `params.tool_call.title`. Any command or path in
  `toolCall.title` longer than 1024 bytes is truncated before being stored or sent, even though `acp.rs:1257-1267`
  already enforces `MAX_PENDING_PERMISSION_BYTES` (256 KiB) over the entire encoded `PermissionRequest` (and cancels any
  request that exceeds it).
- **Defect 2 (dropped toolCall content/locations/title updates on permission request)**:
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:2186-2191` renders the ask bar's command/path/diff details by looking
  up `ask.tool_call` in `self.transcript.tool_call(id)`. In `acp.rs:1275-1280`:
  ```rust
  if let Some(tool) = &wait.tool_call
      && !self.state.open_tools.contains(tool)
      && params.tool_call.content.is_some()
  {
      self.start_tool(&params.tool_call, out);
  }
  ```
  (a) In the standard ACP sequence where `session/update` (`tool_call`, `status: "pending"`) announces the tool call
  first (inserting `tool` into `self.state.open_tools`) and `session/request_permission` subsequently carries
  `toolCall.content` (diff/command text), `toolCall.locations` (file paths), or a refined `toolCall.title`,
  `!self.state.open_tools.contains(tool)` is false, so `on_request` emits no `ToolCallUpdated` and all of those details
  are silently discarded. (b) When `tool` is not yet in `open_tools` and `params.tool_call` carries `locations` (or
  `title`) with `content: None`, `params.tool_call.content.is_some()` is false, so `start_tool` is not called and
  `self.transcript.tool_call(id)` returns `None`, hiding the file paths from the ask bar. (c) Additionally,
  `ToolCallFields` (`acp.rs:394-402`) does not parse ACP's `rawInput` field at all (unverified whether `agy acp`
  populates `rawInput` without `content`, but standard ACP `ToolCall` / `ToolCallUpdate` carries structured command/path
  parameters in `rawInput`).
- How to verify: in `acp/tests.rs`, (1) send `session/request_permission` with a 1500-byte `toolCall.title` and observe
  `PermissionRequest.title` is cut to 1024 bytes; (2) send `tool_call` (`id: "t1"`, `title: "Edit"`, no
  content/locations) followed by `session/request_permission` (`toolCallId: "t1"`, `content: [diff]`,
  `locations: [path]`) and observe no `ToolCallUpdated` event is emitted; (3) send `session/request_permission` with
  `locations` and no `content` and observe no `ToolCallStarted` event is emitted.
- Fix: (1) Keep `params.tool_call.title` untruncated (subject to the existing `MAX_PENDING_PERMISSION_BYTES` check that
  cancels oversized requests rather than silently truncating what the user approves). (2) In `on_request`, if
  `wait.tool_call` is already in `open_tools`, call `self.update_tool(params.tool_call, out)` so any new `title`,
  `locations`, or `content` reaches the transcript and ask bar; if not in `open_tools`, call
  `self.start_tool(&params.tool_call, out)` whenever `content`, `locations`, or `title` is present (and consider
  rendering `rawInput` when `content` is absent).

possible_cover: none proposed_drop: none

### transcript::fit_body (16 KiB per diff side / 32 KiB total), clamp_label (1 KiB title), and snapshot transcript trimming truncate or omit permission ask-bar commands and diffs, violating R-N40W8

Reviewer record `g14/f6` (finding); location:
crates/farhelm-supervisor/src/direct_agent/transcript.rs:48,64-66,121-153,183-239,398-440;
crates/farhelm-supervisor/src/direct_agent/acp.rs:1245-1249,1275-1280,1884-1908 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest **Confidence**: confirmed
**TLDR**: When a directly integrated agent asks for permission to edit a file larger than 16 KiB or run a command longer
than 1 KiB, Farhelm truncates the diff or command before it ever reaches the permission ask bar (and can omit the diff
entirely after a reconnect if earlier transcript events were trimmed), hiding what the user is actually approving.
**Details**:

- `CONTRACT/direct-agents.md` R-N40W8 explicitly promises: "The ask bar shows the exact command, path or diff the agent
  asks about, untruncated" (and `farhelm-proto/src/direct_agent.rs:310` documents `PermissionRequest::title` as "What
  the agent wants to do, untruncated (a command, a path), for the ask bar").
- The desktop GUI ask bar (`crates/gui/farhelm-gui/src/direct_agent/view.rs:2135-2214`) displays `ask.title` and looks
  up `ask.tool_call` in `self.transcript.tool_call(id)` to show the tool call's locations and diff/text body without
  GUI-side truncation.
- However, the supervisor truncates or drops the permission request's content in three places before the viewer ever
  receives it:
  1. **Diff and command-body truncation in `transcript::fit_body`**
     (`crates/farhelm-supervisor/src/direct_agent/transcript.rs:121-153`, called by `acp.rs:1884-1908` `tool_body`,
     including for `session/request_permission` at `acp.rs:1275-1280`):
     `share = (MAX_EVENT_BYTES / 4).max(1024) / parts.len()` = **32 KiB** total across all body parts. For a single
     `ToolBody::Diff`, `old_text` and `new_text` are each clamped to `share / 2` = **16 KiB**
     (`clamp_text(&text, share / 2)`), replacing everything past 16 KiB with `… [N bytes cut]`. With multiple body
     parts, each part's budget shrinks further (`32 KiB / parts.len()`, and parts past `MAX_KEPT_LIST = 64` are silently
     dropped). `fit_event`'s `shrink_body` (`transcript.rs:221-239`) shrinks it further to `MAX_EVENT_BYTES / 6` (~21
     KiB total, ~10.6 KiB per diff side) if the event exceeds `MAX_EVENT_BYTES`. Because ACP sends full-file
     `oldText`/`newText` in diffs, editing any ordinary source file over 16 KiB truncates the diff shown in the ask
     bar—and any destructive change past byte 16,384 (or in a part past index 64) is hidden from the user approving the
     permission.
  2. **Command/title truncation via `clamp_label`** (`transcript.rs:48,64-66`, called at `acp.rs:1245-1249` for
     `PermissionRequest::title` and `acp.rs:1381` for `ToolCallStarted::title`): `MAX_KEPT_LABEL = 1024` bytes truncates
     any command or title longer than 1 KiB with `… [N bytes cut]`, hiding the tail of long shell commands in the ask
     bar.
  3. **Omitted diff on reconnect/snapshot trimming**: `transcript::snapshot()` (`transcript.rs:398-440`) preserves
     `pending_permissions` whole, but `PermissionRequest` only carries `tool_call: Option<String>` by ID—not the
     diff/body itself—while `snapshot()` trims `transcript` to fit the remaining message budget. If output after
     `ToolCallStarted` (e.g., streaming thoughts/other tool calls) pushes `ToolCallStarted` out of the snapshot's
     transcript (or `Transcript::trim`), `self.transcript.tool_call(id)` in `view.rs:2189` returns `None`, leaving the
     ask bar with no diff or command details at all.
- Violated contracts: `CONTRACT/direct-agents.md` R-N40W8 (ask bar shows exact command, path, or diff untruncated),
  `INTERNALS.md` R-STXSN (product part governs observable behavior; module-level `MAX_EVENT_BYTES` / `MAX_KEPT_LABEL`
  budgets in `transcript.rs` silently conflict with R-N40W8).
- Security / priority rationale: The permission ask bar is the user's approval boundary for a Guarded agent. Hiding the
  tail of a diff (>16 KiB) or command (>1 KiB) or dropping the diff on reconnect means the user can approve an edit or
  command whose actual effect was never shown—including under prompt injection against an agent editing an existing >16
  KiB file.
- How to verify: Pass a `ToolBody::Diff` with a 20 KiB `old_text` and 20 KiB `new_text` (differing only near the end) to
  `transcript::fit_body()`; both sides are truncated at 16 KiB and the actual change disappears behind
  `… [20480 bytes cut]`. Pass a 1,500-byte command title to `AcpDriver::on_request` for `session/request_permission`;
  `PermissionRequest.title` is truncated at 1,024 bytes.
- Fix: Surface the conflict with R-N40W8 explicitly: either carry the full diff/command (or computed minimal unified
  hunk diff rather than full-file `oldText`/`newText` truncated at 16 KiB, plus higher or dedicated untruncated ask-bar
  budget pinned alongside `pending_permissions` so snapshot trimming cannot drop it) and fail-closed / refuse
  auto-display as untruncated when a permission payload truly exceeds the wire ceiling (refusing or clearly warning that
  approval cannot show the full action), rather than silently truncating at 16 KiB / 1 KiB. **possible_cover**: none
  **proposed_drop**: none

### Triage notes

Both `g13/l2` and `g14/f6` suggested `highest` (consent-prompt integrity under R-N40W8). `g13/l2` noted mild uncertainty
if real ACP agents never send >1024-byte titles or late details; recorded in `highest`.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g13/l2` (finding, verified), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 7
- `g14/f6` (finding, duplicate), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 22

## Follow-up through f677bd92

A mid-turn send can leave an earlier diff on screen when approving changed work.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### Permission details can show an earlier turn’s diff instead of the one being approved

Reviewer `send/s27`, log line 85, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1490-1493,1564-1572,1906-1918`

TLDR After a mid-turn send, an approval can show the old file change or command while the answer goes to the request
carrying different details.

Details: R-S4ME6 carries active calls across superseded turns.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 supervisor acp.rs:1580-1583,1654-1662,2131-2137 keeps their IDs. For an
approval that supplies a new body for such an ID, :1955-2008 skips start_tool when the ID is already open and saves no
new body. GUI direct_agent/view.rs:2814-2834 displays the request title but gets the details from the transcript by that
ID, even if that retained row describes the preceding operation. :2858-2898 and :1612-1624 send the new option to
acp.rs:2320-2345, which maps it to the new permission RPC. No takeover, redraw race or malformed user input required.

R-N40W8 CONTRACT/direct-agents.md:147-150 “The ask bar shows the exact command, path or diff the agent asks about,
untruncated”. Preserve the request's own details with its permission and render those or refuse an ambiguous request.

Check a carried call and a later request with revised content for the matching ID.

Bucket highest for possible consent to different work. Confirmed source path given changed permission details for a
carried ID, no claim of observed vendor behavior, or that this grants permission without user input.

possible_cover R-S4ME6 requires keeping calls running but never authorizes ignoring revised approval details. restore/r5
concerns reuse of permission choices across attachments, different cause. proposed_drop false. Cross-turn exposure
verified against the parent of e8c8f0ae711a54939abeca3e16fd4453f046b658, acp.rs:1474-1498. Previously the turn end
drained open_tools before sending the next prompt. The same-turn limitation predates this patch. The reviewed version
carries those IDs (:1564-1572,2034-2039) and skips the new details (:1884-1890,1906-1918). GUI
view.rs:2442-2447,1344-1352 selects the old details and answers the current request via acp.rs:2222-2247.

At tip acp.rs:2644-2654 retains no separate permission body and GUI transcript.rs:665-671,1147-1162 uses the most recent
matching row’s locations and body. This requires an agent supplying updated details for a still-open call, not an ID
collision or a user misreading a previously correct prompt. acp/tests.rs:954-979 uses only an ID and title. The highest
bucket reflects the consent consequence on that supported input, with actual vendor incidence unknown. Interface
synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. restore/r19 involves checkpoint restoration (supervisor
checkpoint.rs:259-288,426). ready/r18 involves a previous run across the Restart separator (GUI
transcript.rs:497-509,665-671). In s27 the viewer can stay attached throughout a single run with a complete transcript,
and acp.rs:1996-2008 never emits the revised content. Neither restoring every row nor restricting lookup to the current
run fixes that omission. Request-bound details would address this shared dependency.
