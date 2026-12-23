# The transcript can jump on every redraw at one exact table heading height

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

On a display with a fractional scale, at a window height where a table's column titles take exactly a quarter of the
transcript, the text a scrolled-up reader is on can jump by the height of the titles each time the view redraws, and
links stay held back.

## Details

Bucket: `other`. It needs one exact height ratio, but it does not correct itself until the user scrolls or resizes, so
`FILTER.md` was not applied.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `tables-parts-and-titles/f2` (findings log line 2); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:8691`. Source and contract analysis only.

Commit: 791bdf8592ac129064ab10962e5a33a88141da8d.

Details: TableBlock::prepaint (grid.rs, `pins = head.size.height <= view.size.height * PINNED`) uses the heading's own
layout size and the content mask's height, and records heading_room as the heading's height or 0. The next frame's
anchor canvas in view.rs repeats the test with places.height(row) (the difference of two window positions, each less the
content origin) against bounds.size.height * PINNED, and moves the scroll offset by the difference between its answer
and the recorded one. GPUI snaps layout to device pixels and divides by the scale (vendor/gpui-pre/src/taffy.rs
layout_bounds), so at scale 1.5 the two heights of one heading differ in the last bits; the code comment there says so.
The 0.5 px tolerance is applied only after the threshold test, so it absorbs a small difference in height but not the
two tests disagreeing: then grown is plus or minus the whole heading, with nothing having changed. TableBlock records
the same answer again in that frame, the offset recorder stores the shifted offset, so `offset == last` holds, and the
next redraw moves by the same amount again. shown.shift() also runs each time, which drops hovers and presses. The
regression test links_open_below_a_pinned_heading_at_a_fractional_scale covers unequal heights away from the threshold
only. Fix: decide once and share the answer (the canvas could compute pins and hand it to TableBlock), or compare in
whole device pixels in both places.

Suggested bucket: other. It needs a fractional scale and one exact height ratio, and scrolling or resizing gets out of
it. Confidence: confirmed by source and arithmetic, not observed in the app. A standalone f32 evaluation of the two
expressions (scratch/threshold.ts) over exact 1:4 pairs at scales 1.25, 1.5 and 1.75 had them disagree in about 40
percent of the sampled positions, for example at scale 1.5 with a 60 px heading in a 240 px view and the heading 1477 px
into the content (device pixels). Mostly TableBlock says pinned and the canvas says not, so each redraw scrolls down by
one heading until the table ends.

possible_cover: none known.

proposed_drop: none
