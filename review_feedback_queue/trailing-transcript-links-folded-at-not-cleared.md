# Pointer hold after toggling a line or tool drawer is not cleared on move off rows, leave, or inert

Reviewed commit: bedf7a542fc04d4ab5edc25e1ea8564b9ce3a322

## TLDR

After clicking a shortened path, Markdown link label, or folded tool call reveals a live link under the pointer, moving
the pointer off the row into empty transcript space or out of the transcript (or opening a modal or switching tabs) does
not clear the stationary-pointer hold. Moving back to that coordinate leaves the link unhoverable and unclickable and
keeps row tooltips hidden until the pointer moves over a transcript row at another coordinate.

## Details

Bucket: `other` (minor UX defect: link stays held back and tooltips stay suppressed until the pointer crosses a
transcript row at a different coordinate).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `TranscriptLinks::folded_at` is omitted from `moved`, `left`, `went_inert`, and empty `drawn`

Reviewer record `direct-agent-readable-replies/l2` (finding, log line 7); location:
`crates/gui/farhelm-gui/src/direct_agent/links.rs:835-855,874-925` (introduced in
`422c33489d161d501ce342b249957d5efb5d3cf2`, present at `bedf7a542fc04d4ab5edc25e1ea8564b9ce3a322`).

- Reviewed commit: `bedf7a542fc04d4ab5edc25e1ea8564b9ce3a322`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Triggering the dead-link symptom requires returning to the exact pixel coordinate `at` without crossing
  another transcript row at a different coordinate, or having a dialog or tab switch leave the pointer at `at`.

In `direct_agent/links.rs:835-842`, `TranscriptLinks::line_toggled` sets `self.folded_at = Some((position, None))`, and
`repainted` (`links.rs:956-965`) populates it with the live link that landed under `position`. While `self.folded_at`
holds `position`, `moved_over_row` (`links.rs:874-880`) and `pressed` (`links.rs:1084-1088`) ignore pointer events at
`position`, and `line_help` (`links.rs:847-850`) suppresses tooltips on open lines and drawer heads.

However, `folded_at` is cleared only in `moved_over_row` (`links.rs:881`, which runs only when the pointer moves over a
transcript row) and in `repainted` (`links.rs:966`, which returns early when `!self.over` and runs only on redraws).
Neither `moved` (`links.rs:898-907`, moves over empty transcript space below or between rows without notifying when
`hover` is already `None`), nor `left` (`links.rs:924-935`, leaving the transcript), nor `went_inert`
(`links.rs:791-796`, modal scrim covering the surface), nor `drawn` when rows are emptied on tab switch (`links.rs:480`,
`view.rs:1783`) clears `self.folded_at`.

This violates `CONTRACT/direct-agents.md` (`R-Z6HX9`) and `direct_agent/INTERNALS.md` (`R-NFHM0`), which specify that
the link is held back only "until the pointer moves" and that going inert or switching to a shell tab ends link
hover/gesture state.

Fix: Clear `self.folded_at` in `TranscriptLinks::moved` when `position != at` (notifying if cleared), in
`TranscriptLinks::left`, in `TranscriptLinks::went_inert`, and in `TranscriptLinks::drawn` when `self.rows.is_empty()`.

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-readable-replies/l2` (finding), group `direct-agent-readable-replies`, findings log line 7
