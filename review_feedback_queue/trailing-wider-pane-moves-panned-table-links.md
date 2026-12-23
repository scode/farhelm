# Widening the pane slides a panned table's links under a still pointer

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

If a wide table is panned to its right end and its pane gets wider without the pointer moving (a window-manager
shortcut, for example), the table's text slides sideways. A web address or file that slides under the pointer can be
clicked at once, although links moved there by a table are supposed to do nothing until the pointer moves. A click aimed
at one link can open another.

## Details

Bucket: `other`. A second reviewer checked this independently (`tables-drawing/c5`).

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `tables-parts-and-titles/f1` (findings log line 8); location:
`crates/gui/farhelm-gui/src/direct_agent/grid.rs:368`. Source and contract analysis only.

Commit: ba26d0b5888bddf1ed534385f24b13879868e6f2 introduced the clamp that moves the view (pan.rs Pans::offset); the
detection that misses it was wired in #5940 and rewritten, still keyed on widths only, in
791bdf8592ac129064ab10962e5a33a88141da8d.

Details: columns.rs fit() leaves every column at its narrowest while the room is smaller than their sum (spare is
negative, so `more > 0` never holds), so grid.widths is identical before and after the pane widens as long as the table
still overflows. grid.rs lay_out then computes a smaller `most` and calls self.pans.offset(table.id, held.most), which
clamps the stored offset (pan.rs Pans::offset: `*offset = (*offset).min(most)`), so grid.pan changes and the cells are
drawn at another x (view.rs table_row, `.ml(-grid.pan)`). The only check for text a layout moved is
Tables::columns_moved (grid.rs:368-379), which compares grid.widths and not grid.pan, so view.rs table_grids never calls
links.table_moved. The other caller, pan_table, is not on this path, and take_shifted covers only pinned headings.
TranscriptLinks::repainted therefore finds the new link with folded_at unset, gives it the hover, and a click acts. A
press already held on a link is likewise not dropped. This contradicts R-NFHM0 ('Discard stale hits, checks and presses
on pan or reflow. Apply the toggle hold to links moved under the pointer by table layout or pan') and R-Z6HX9 ('A link
moved under the pointer by table layout or panning waits for pointer movement too').

Stated reason: none found for comparing widths only, in grid.rs, view.rs, or the direct_agent INTERNALS and HISTORY. The
doc comment on Tables::drawn gives its purpose as telling 'when a table's text has moved sideways', which widths alone
do not do.

Other movers checked by reading, all covered: a streamed row that widens a column, and a changed text size, both change
widths and are reported; a narrower pane with columns at their narrowest only raises `most`, so cells stay put; an
approval bar takes height, not width, and the heading changes it causes go through take_shifted; a table seen for the
first time, or after a reattach, counts as moved. A widened pane over a panned, still overflowing table is the only
unreported case found.

No test widens a pane over a panned table. Source analysis only, not executed. Verify: draw a wide table with links,
swipe to its right end, rest the pointer over a cell, widen the pane by about a column while it still overflows, click
without moving; expect no opened URL. Fix: keep the drawn pan beside the widths in Tables::drawn and report a table as
moved when either differs, taking care that a pan already reported by pan_table is not harmful to report again.

Suggested bucket: other. The result is an unintended link opening or a file save, it needs a width change with a still
pointer and a click right after, and nothing is lost. Confidence: confirmed by source for the missing hold.

possible_cover: none known.

proposed_drop: none
