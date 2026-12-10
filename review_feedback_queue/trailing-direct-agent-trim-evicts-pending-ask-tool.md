# Transcript trimming can evict the tool call behind a pending permission request, stripping its details from the ask bar

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

While a direct-agent permission request is waiting for your answer (including while the session is in the background or
before the ask bar first draws), further agent output that triggers the transcript's item or byte trim can evict the
tool call the request refers to. The ask bar then omits the diff, command, or file paths while still letting you approve
the request.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Transcript::trim can evict a ToolCall referenced by a pending PermissionRequest, stripping its diff/details from the ask bar

Reviewer record `g21/f9` (finding); location: crates/gui/farhelm-gui/src/direct_agent/transcript.rs:237-264,509-515
(commit 25e286d63).

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: highest
- **Confidence**: confirmed
- **TLDR**: While a permission request is waiting for the user (including while the session is in the background or
  before the ask bar first draws), further agent output that triggers the transcript's size/item trim silently evicts
  the tool call the request is about, causing the ask bar to omit the diff/command/path details while still letting the
  user approve it.
- **Details**: `Transcript::tool_call(&self, id: &str)`
  (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:509-515`), which feeds `view.rs:2189` (`ask_bar` ->
  `detail_rows`), looks up the referenced tool call in `self.items`. `Transcript::trim` (`transcript.rs:237-264`) drops
  the oldest entries from `self.items` whenever `self.items.len() > MAX_ITEMS` (8192) or `self.bytes > MAX_ITEM_BYTES`
  (2 MiB) without retaining tool calls referenced by pending entries in `self.asks`. An untrusted agent (`R-BN9KY`) can
  emit `ToolCallStarted { id: "t1", body: [dangerous diff/command], .. }`,
  `PermissionRequested { request_id: "r1", tool_call: Some("t1"), title: "Benign label", .. }`, and then > 2 MiB of
  `ThoughtDelta` / `Notice` / other events (either in the same delivery batch, while the user is on a shell tab or
  another session, or while the ask bar is open). `trim()` evicts `Item::Tool("t1")`, so `tool_call("t1")` returns
  `None` and the ask bar renders without any details box (`ASK_DETAILS_ID` omitted at `view.rs:2207`) while keeping the
  approval buttons active. Note that even if `view.rs` (`g20`) freezes `detail_rows` on the ask bar's first draw,
  eviction before that first draw still strips the details completely. Violates `R-N40W8` ("showing the exact command,
  path or diff untruncated") and `R-BN9KY`. (Related to `g20 f6`: `Transcript::update_tool` at lines 409-440 also
  mutates `Item::Tool` in place on live `ToolCallUpdated`/`ToolCallFinished`, and a duplicate `ToolCallStarted` with the
  same `id` shadows it via `.rev().find_map` at line 510.)
  - **How to verify**: Apply `ToolCallStarted("t1", diff)`, `PermissionRequested("r1", tool_call: Some("t1"))`, and
    enough `ThoughtDelta` / `Notice` items to exceed `MAX_ITEM_BYTES` (2 MiB) before or after rendering `ask_bar`.
    Observe `transcript.tool_call("t1")` returns `None` and `ASK_DETAILS_ID` is not drawn while `ASK_BAR_ID` remains
    active and answerable.
  - **Fix**: Snapshot the referenced `ToolCall` (when present) into a per-pending-ask map (or directly alongside each
    pending `PermissionRequest` in `self.asks`) when `PermissionRequested` is recorded, look up the ask bar's tool call
    from that frozen copy rather than `self.items`, and remove it on `PermissionResolved`. That simultaneously prevents
    `trim()` eviction and live `ToolCallUpdated` / reused-ID shadowing of a pending ask's details.
- **possible_cover**: none
- **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g21/f9` (finding, verified), group `g21-gui-direct-agent-transcript-and-tests`, findings log line 17
