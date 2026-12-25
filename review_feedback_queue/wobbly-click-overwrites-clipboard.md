# A click in a terminal that wobbles by a pixel or two replaces the clipboard with one stray character

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user copies an error message in the browser, clicks in a Farhelm terminal to focus it, and pastes. If the pointer
moved a pixel or two between pressing and letting go, the paste can be a single letter. The click counted as a
selection, Farhelm copied the one character under it, and the text they had copied is gone from the clipboard. If the
pointer crossed into the next row, up to a row of terminal text is pasted instead. Only a one-character highlight hints
at it. On a link, the same wobble makes the click do nothing.

## Details

Without mouse reporting, a plain press starts a character selection at the nearest cell boundary
(`crates/gui/farhelm-gui/src/terminal/attached.rs:4304`). `drag_moved` (4367) extends it on every move, with no minimum
distance. The boundary rounds at the middle of a cell (`selection_cell`,
`crates/gui/farhelm-input-mapping/src/pointer.rs:91`), so one pixel is enough when the press was near the middle.
`end_selection` (4448) then writes any selection that is not empty to the clipboard.

For links, `link_released` (2890) allows `CLICK_JITTER`, but then returns silently when any text is selected. A wobble
across a cell's middle therefore loses the click. R-Y6G4A says that "small pointer jitter still counts as a click".

The test `a_quick_alt_click_moves_the_programs_cursor` moves one cell, calls it "a nudge ... which still counts as a
click", and asserts that the clipboard became that one character.

Fix: do not extend or copy until the pointer has left the click jitter radius. Keep double click, triple click and
Shift-click as they are, and leave a deliberate selection of one character possible by a longer movement and by double
click. Verify with a press just left of a cell's middle, a two-pixel move and a release: the clipboard should be
unchanged, and a link should open.

Confidence: confirmed from source. Unverified: how often a real hand crosses a cell's middle during a click.

Suggested bucket: `high`, borderline. The clipboard can be filled again, so this is not `highest`, but clicking and
pasting is everyday use and the replacement is silent. `other` fits if it turns out to be rare.

Possible cover: R-D132T and R-TASG4 specify that completed selections are copied and say nothing about a click that
wobbles.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
