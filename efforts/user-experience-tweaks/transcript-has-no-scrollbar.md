# A directly integrated agent's conversation has no scrollbar

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After an hour's work you want to reread the answer to your second prompt. You look for a scrollbar to drag and there is
none, not even while scrolling. You turn the wheel through every reply without a sign of how far you have come or how
much is left. Afterwards you want to return to the newest reply, but a button for that appears only when new output
arrived meanwhile. A shell tab in the same session does have a scrollbar.

## Details

The scroller (about `crates/gui/farhelm-gui/src/direct_agent/view.rs:9654`) scrolls vertically, and its wrappers add
focus and keys only. The pinned GPUI draws no bar for such a region. The app's own `Scrollbar` is used in
`crates/gui/farhelm-gui/src/terminal/attached.rs:1579` for terminals and in `view.rs:7886` for a table's columns. The
button that jumps to the end is drawn only when there are new lines (`view.rs:9779`).

Verify by searching for `Scrollbar::new`. Fix: put the existing scrollbar beside the transcript, shown on hover and
while scrolling as in a terminal, and offer a way to the end whenever the reader isn't there.

Suggested bucket: `high`, at the low end: it affects every long conversation on the main reading surface. `other` is
defensible, since the wheel and keys work. Confidence: confirmed from source.

Possible cover: none that accepts it. `CONTRACT/direct-agents.md:204` has a work group opening "on the transcript's own
scrollbar", and the desktop module's `CONTRACT.md:681` speaks of the transcript's width changing "with its scrollbar",
so the spec assumes one exists.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
