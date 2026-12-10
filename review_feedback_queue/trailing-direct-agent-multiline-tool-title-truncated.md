# Multi-line direct-agent tool titles drop lines after the first, and the ask bar omits the tool call's title

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

When a directly integrated agent runs a tool call with a multi-line title (such as a multi-line shell command), lines
after the first are silently dropped even when the tool drawer is open. Worse, when the agent asks for permission
referencing that tool call without repeating the title in the permission request, the ask bar omits the tool call's
title completely — hiding the command you are approving.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Multi-line tool titles lose lines 2..N in open drawers and detail_rows omits call.title from the ask bar

Reviewer record `g21/f2` (finding); location: crates/gui/farhelm-gui/src/direct_agent/transcript.rs:647-671,858-870
(commit 25e286d63).

Revised in Turn 2 with exact line numbers.

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: highest
- **Confidence**: confirmed
- **TLDR**: When a directly integrated agent runs a tool call with a multi-line title (such as a multi-line command),
  lines after the first are silently dropped even when the tool drawer is open, and when the agent asks for permission
  referencing that tool call without repeating the title in the permission request, the ask bar omits the tool call's
  title entirely — hiding what command the user is approving.
- **Details**: In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:647-671`, `Transcript::laid_out` for
  `Item::Tool(call)` explicitly comments (lines 647-648): "A title can run over lines (an execute call's command, say).
  The header is one row, so it shows the title's first line laid out like any agent text (R-67S0N); the drawer and the
  ask bar show the rest." However, line 649-652 takes only `.next()` of `layout_lines(&call.title)` for the header row,
  and the `if open` block (lines 659-671) renders only `call.locations` and `call.body`, silently discarding lines 2..N
  of `call.title`. Likewise, `detail_rows(call)` (lines 858-870), which feeds the ask bar's uncapped details box
  (`view.rs:2186-2206`), renders only `call.locations` and `call.body` and never includes `call.title`. On the
  supervisor side (`crates/farhelm-supervisor/src/direct_agent/acp.rs:415-419,1245-1284`), an ACP agent's
  `session/request_permission` may reference an already-started `toolCallId` while omitting `params.tool_call.title`
  (falling back to generic `"The agent asks for permission"`) or supplying a benign summary title while the tool call's
  own `title` carries a multi-line command (e.g., `"echo ok\nrm -rf ~"`). In that case, the dangerous lines appear
  neither in the open tool drawer above nor in the ask bar, violating `R-N40W8` ("showing the exact command, path or
  diff untruncated") and `R-BN9KY` (agent output is untrusted). Notice `transcript.rs:1774`
  (`a_tool_headers_title_is_its_first_line`) only checks the header row `rows[0]` for `"make\nmake install"` and never
  checks whether `"make install"` appears in the open drawer.
  - **How to verify**: Construct a `ToolCallStarted` with `kind: ToolKind::Execute`, `title: "make\nrm -rf build"`,
    empty `body`, and inspect `transcript.rows()` (only 1 row `run make`; `rm -rf build` is absent) and
    `detail_rows(call)` (empty `Vec`). Pair it with a
    `PermissionRequest { tool_call: Some("x1"), title: "The agent asks for permission", .. }` and inspect the ask bar.
  - **Fix**: Include remaining lines of `layout_lines(&call.title)` (lines `1..`) at the start of an open tool drawer's
    body in `laid_out`, and include all lines of `layout_lines(&call.title)` in `detail_rows(call)` (or pass `ask.title`
    so it is omitted only when byte-identical to `ask.title`). Update `a_tool_headers_title_is_its_first_line`
    (`transcript.rs:1774`) and ask-bar tests (`tests.rs:1066`) to assert that multi-line tool titles appear in full.
- **possible_cover**: none
- **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g21/f2` (finding, verified), group `g21-gui-direct-agent-transcript-and-tests`, findings log line 13
