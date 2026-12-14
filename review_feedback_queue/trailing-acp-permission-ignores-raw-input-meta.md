# ACP permission requests ignore rawInput and _meta without a spec rationale accepting the gap

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd

## TLDR

Farhelm ignores ACP `rawInput` and `_meta` fields when displaying permission prompts, so if an agent puts command
arguments only there behind a generic title, you will not see those arguments before clicking Allow. `R-2G0T3` states
that those fields are ignored but omits the rationale (`acp.rs:3970`), so triage should decide whether to document the
accepted gap in `R-2G0T3` or cancel/display such requests.

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Independent drop check (`DR3`): `DISAGREE` on dropping under `R-2G0T3`
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:506-513`). `R-2G0T3` describes what is ignored (*"Only the
display fields ACP defines count (the title, content and locations); `rawInput` and `_meta` never do."*), not _why_
ignoring them rather than rendering or cancelling is accepted (the rationale lives only in a code comment at
`acp.rs:3970-3972`).

### ACP permission requests ignore rawInput and _meta, so arguments sent only there are hidden before Allow

Reviewer record `perm-whole-action/f6` (finding, log line 18); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3970`.

Revision: expanded `proposed_drop` and `Details` with the full verbatim `R-2G0T3` paragraph
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:506-513`), the boundary against `R-N40W8`, and the code-vs-spec
rationale distinction for the independent drop check. Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd
(confirmed unchanged at HEAD ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: highest (security if an ACP
agent sends a generic `title` like `"Run tool"` with no `content`/`locations` and puts the actual command/arguments only
in `rawInput` or `_meta`: the user would click Allow without seeing those arguments) Confidence: confirmed (direct
source inspection of `ToolCallFields` at `acp.rs:870-877` and `Supplied::of` at `acp.rs:3970-4049`) proposed_drop:
spec-accepted in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-2G0T3` (lines 506-513), verbatim: "A
request carries the whole action it asks about beside its options: the title, the paths and the body (a diff, a
command), as the agent gave them, except that a diff drops identical lines around its change as R-BGGMT sets out, and
never cut to the transcript's event bound, so a viewer needs nothing from the transcript, whose copy of the call may be
cut or trimmed away. Only the display fields ACP defines count (the title, content and locations); `rawInput` and
`_meta` never do. A field the request leaves out is what the agent last reported for that call while it runs (for the
title, the call's own title, below); the driver keeps each running call's action whole for this, at most 256 KiB for one
call and 512 KiB for all of them, and a call past either keeps none. So a whole-file diff of a large file fits when its
change is small, and one whose kept lines pass the bounds is cancelled."

Boundary & nuance for the independent drop check:

- Covered by `R-2G0T3`: ignoring `rawInput` and `_meta` (neither displaying them nor cancelling a permission request
  when they are present) is explicitly stated in `R-2G0T3`'s detail text ("Only the display fields ACP defines count
  (the title, content and locations); `rawInput` and `_meta` never do.").
- Not stated in `R-2G0T3` itself: the _why_ appears only in the code comment at
  `crates/farhelm-supervisor/src/direct_agent/acp.rs:3970-3972` ("Only the display fields ACP defines (`title`,
  `content`, `locations`) count. `rawInput`, whose shape is the agent's own and cannot be shown faithfully, and `_meta`
  never do."), not in `R-2G0T3`'s detail text. Under the strict "only when the rule's own detail text says the behavior
  is accepted and why" test, the drop check should decide whether to accept the drop as-is or keep it solely as a
  spec-rationale / boundary question against `CONTRACT/direct-agents.md`, `R-N40W8` ("The ask bar shows the exact
  command, path or diff the agent asks about, untruncated").
- Outside `R-2G0T3`'s exclusion: anything inside ACP's three display fields (`title`, `locations`, `content`) IS covered
  and is NOT dropped (malformed `ToolCallFields` and `diff` parts are tracked separately in `f1` and `l3`).
  possible_cover: none Caveats: Only affects ACP agents that put actionable tool parameters exclusively in `rawInput` or
  `_meta` without reflecting them in ACP's display fields (`title`, `locations`, `content`). TLDR: Farhelm deliberately
  ignores ACP `rawInput` and `_meta` fields when showing permission requests; if an agent places command arguments only
  in `rawInput` and uses a generic title, the ask bar will not show those arguments before Allow. Details: In
  `crates/farhelm-supervisor/src/direct_agent/acp.rs:870-877` and `3970-4049`, `ToolCallFields` omits `rawInput` and
  `_meta`, so `Supplied::of` neither renders them in `PermissionRequest` nor cancels a request that carries non-empty
  `rawInput`/`_meta`. Recorded as `kind: "finding"` with `proposed_drop` per the critical drop rule because it touches
  the `highest`-bucket permission-display boundary and `R-2G0T3` explicitly excludes `rawInput` and `_meta`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-whole-action/f6` (finding), group `perm-whole-action`, findings log line 18
