# A terminal scrolled back shows no sign of new output and has no way to jump to the latest

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user scrolls up in a terminal to check something, looks away, and comes back. The terminal shows the old text and
never changes, exactly as if the agent had stopped. Nothing says that newer output exists below. To return they must
know to drag a scrollbar that appears only under the pointer, press Shift+Page Down many times through as many as 12,000
lines, or type, which sends input to the agent.

## Details

Confidence: confirmed from source, not run. Suggested bucket: `other`. Holding still while scrolled back is right and
familiar; the missing sign and the missing way back mislead without losing anything. The session's row can still show
that the agent is working.

The viewport keeps its anchor through new output, on purpose. `Viewport::is_following`
(`crates/gui/farhelm-grid-model/src/viewport.rs:127`) knows the difference, but nothing the user sees depends on it. The
scrollbar is the only sign, and `scrollbar_shown` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1558-1559`) draws it
only while the pointer is over the terminal and for `SCROLLBAR_HOLD` (800 ms) after a scroll.

The only scroll commands are the page keys (`ScrollTerminalPageUp` and `ScrollTerminalPageDown` in
`crates/gui/farhelm-gui/src/actions.rs`). There is no key for the end.

To verify: search the terminal sources for anything drawn when `is_following` is false.

Fix: show a small control such as "New output below" while the view is scrolled back and output has arrived, and give it
a key.

Possible cover: none found in the terminal, session view or grid model rules.

This came from the whole-product user-experience review, by source reading only.
