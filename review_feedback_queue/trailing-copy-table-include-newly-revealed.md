# Copy table can include a newly revealed URL before its row is painted

Reviewed commit: dbdbb4828acdc21740a8394d151285b196eade9f

## TLDR

A quick Copy table after an early label click can copy a URL still hidden in the visible table.

## Details

Review chat-9/l5 at dbdbb4828acdc21740a8394d151285b196eade9f

Synthesis resolves the dispatch question. In vendor/gpui/src/window.rs:2626-2636,6965-6969,7174-7208 mouse input
hit-tests and dispatches against the rendered frame with no dirty redraw. elements/div.rs:3145-3158,3275-3309 retains
down and invokes click on up without requiring a new frame. Key dispatch at window.rs:7254-7257 does draw when dirty,
but this is separate from presentation at 2398-2434 and neither a key nor a frame callback is required between pointer
events. R-2J825 concerns different input means, not this all-pointer path. R-NZ6AQ also requires the drawn text. In
crates/gui/farhelm-gui/src/direct_agent/view.rs:8875-8887 the reveal replaces the copy source immediately and marks
selection edits, leaving the frame Drawn. The previous Copy table handler at 9745-9763 captures only the table ID. If
clicked before repaint it passes 10092, finds the unchanged table and copies the new sentences at 10102-10106. Compare
the drag guard at 7702-7710 and the reset at 12589-12590. R-Z6HX9 requires displayed spelling. Verify by tracing a
pointer activation on the outgoing frame (components/mod.rs:564-567) as already assumed for a second drag at 8880. Bind
the copy to the rendered spelling or refuse while the table has a pending reveal.

Suggested bucket: other — The timing window is short, and the consequence is incorrect clipboard text. Confidence:
confirmed by source for queued pointer events before the next frame. No execution or frequency estimate.

Possible coverage: none
