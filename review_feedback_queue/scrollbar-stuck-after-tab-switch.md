# A tab left while the pointer was over it keeps its scrollbar showing on return

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With the pointer over a terminal that has scrollback, switch to another tab by shortcut, move the pointer out of the
terminal, and switch back. The scrollbar shows and stays, as if the pointer were over the terminal, until the pointer
enters it and leaves again.

## Details

Bucket: `other`. Cosmetic: a scrollbar stays visible until the pointer enters the terminal and leaves again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-1/f4`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:1743`

scrollbar_shown (attached.rs:1548-1550) is true while pointer_over is, and pointer_over changes only in the grid's hover
listener (2554-2555). A hidden tab is not drawn, so it gets no leave event, and tab_hidden (1743-1752) does not reset
the flag. When the grid is drawn again GPUI starts its hover state at 'not hovered' and calls the listener only on a
change (vendor/gpui/src/elements/div.rs, the hover_listener block at 3302-3345), so with the pointer elsewhere it is
never told. The same stale flag lets grid_measured (1028-1036) and a release (2395) go on looking up links under the
pointer.

Verify: a set test with history that rests the pointer on the agent terminal, steps to t1, moves the pointer out and
steps back would find scrollbar_shown() true after the hold.

Fix: in tab_hidden set pointer_over to false and drop the hover (hover_link_at(None)).

Confidence: confirmed from source, not executed.

GPUI keeps an element's state only if the element was drawn in the frame just finished
(`vendor/gpui/src/window.rs:1248-1252` copies accessed keys only, and the clear at 1172 drops the rest), so a grid drawn
again after its tab was hidden does start as not hovered.
