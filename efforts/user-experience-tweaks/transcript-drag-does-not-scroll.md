# A reply longer than the pane is hard to copy: dragging to the edge doesn't scroll

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent writes a two-screen plan and you want it in an issue. You press on its first line, drag down past the bottom
of the conversation and wait for it to scroll, as it does in a shell tab of the same session. Nothing moves. When you
release, only the part that was in view is copied, and you may not notice until you paste. There is no Copy reply, no
select-all and no Shift-click to extend. Turning the wheel while holding the button seems to be the only way, and
nothing suggests it.

## Details

A drag grows only from a row's own mouse-move listener (`crates/gui/farhelm-gui/src/direct_agent/view.rs:7348`, calling
`select_over` at `view.rs:6047-6077`), which never moves the scroll position. The transcript's own listener follows only
links and table pans. `select_start` (`view.rs:6030`) always begins a new selection and ignores Shift. The only copy
control is Copy table (`view.rs:7674-7692`). The terminal scrolls during such a drag
(`crates/gui/farhelm-gui/src/terminal/attached.rs:4057-4115` and `schedule_drag_scroll` at 4412).

Verify by reading those places, or by dragging below the pane in a long reply. Fix: the terminal's drag scroll,
Shift-click to extend, or a Copy control on a finished reply. The last would also answer
`reply-markdown-cannot-be-copied` from the same review if it copied the source.

Suggested bucket: `high`. Copying a long answer is common and the result can be silently partial. `other` is defensible
because the wheel probably works during a drag. Confidence: confirmed for the missing scroll and controls; that the
wheel extends a held drag was inferred from `select_over`.

Possible cover: none found. R-NZ6AQ specifies row selection and does not mention dragging past the edge.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
