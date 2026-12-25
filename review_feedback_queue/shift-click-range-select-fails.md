# Click, scroll, Shift-click selects nothing in a terminal, and extending upward drops the old selection

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The usual way to select a long stretch is to click at its start, scroll, and Shift-click at its end. In a terminal that
does nothing: no highlight, nothing copied, no hint. The user must hold a drag past the edge while the text scrolls by.

Extending also works in one direction only. After selecting a paragraph, a Shift-click on the line above it leaves only
that line selected and drops the paragraph, and that shorter text is what gets copied.

## Details

A plain press stores an empty selection at the clicked boundary
(`crates/gui/farhelm-gui/src/terminal/attached.rs:4304`), so the place is known. The Shift branch (4291-4301) requires a
selection that is not empty, so a Shift-click after a plain click falls through and starts another empty selection.

With a selection present, the branch anchors at `current.start` whichever side the click is on, and `Selection::new`
(`crates/gui/farhelm-grid-model/src/selection.rs:47`) orders the two ends. For a click before the start, the result runs
from the click to the old start and leaves the original text out.

`shift_click_extends_a_word_drag_grows_and_a_lost_release_ends` covers only extending forward.

Fix: extend from an empty selection too, and anchor at the end that is farther from the click. A plain click is then the
anchor for the next Shift-click until input clears it. On Linux this must be settled together with
`linux-second-shift-drag-extends-first.md`, where Shift should not extend at all. A Shift-click that lands on a file
link also downloads it (`double-click-to-copy-opens-link.md`).

Confidence: confirmed from source.

Suggested bucket: `other`. Dragging works, and the highlight shows the result.

Possible cover: none in the rules. The code comments say that the gestures follow the old app and xterm.js, which
explains the behavior and does not accept it.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
