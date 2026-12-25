# New output scrolls the text away while the user is selecting it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent has printed a command and goes on writing below it. You press on the command and drag to its end. New lines
arrive, everything moves up, and the pointer is now over later text, which the next small movement adds to the
selection. The release copies the wrong lines over whatever was on your clipboard. Scrolling up a little first avoids
it, but nothing suggests that.

## Details

`follow_tail` scrolls to the bottom on every frame while the view follows new output
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:9301-9303`). Nothing in it looks at the selection, and only a scroll
up or opening a work group ends the following (`view.rs:7008` and `9251`). `select_over` (`view.rs:6047`) takes
whichever row is under the pointer as the end of the selection. Table columns are already held still while a button is
down, for the same reason (`lay_out` in `grid.rs`).

Verify by reading `follow_tail`. Fix: don't follow while a selection is being dragged, and resume at the release.

Suggested bucket: `other`. The highlight shows what is selected and a second try usually works. A terminal's view also
goes on following during a drag, which weakens the case for a change here alone. Confidence: confirmed from source.

Possible cover: R-Q76YA says the transcript is scrolled to its bottom on every frame while following. It doesn't mention
a drag. `growing-reply-drops-selection-silently` from the same review is a different fault in the same moment.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
