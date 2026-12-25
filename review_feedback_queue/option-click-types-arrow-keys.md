# On a Mac, a quick Option-click or Option-double-click in an agent that uses the mouse types arrow keys into it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a drag copies nothing in an agent that uses the mouse, Farhelm tells Mac users to hold Option while dragging. A
user who then Option-double-clicks a word to copy it, or lets go of an Option-drag almost at once, also makes Farhelm
type a burst of arrow keys into the agent. In a question or permission menu that can move the highlighted choice. In the
prompt it can move the cursor or step through earlier prompts and replace the draft. The agent seems to change by
itself, and nothing says that Farhelm typed anything.

## Details

Option is the Mac's forcing key for a local selection under mouse reporting (R-D132T,
`crates/gui/farhelm-gui/src/terminal/attached.rs:4239`). A quick Option-click is also the gesture that moves the
program's cursor to the clicked cell. `end_selection` (4448) calls `alt_click` when the release has Option held and
comes within 500 ms, and `alt_click` (4473) refuses only when more than one character is selected, the view is scrolled
back, or the program has ended. It does not look at mouse reporting.

`move_to_cell` (`crates/gui/farhelm-input-mapping/src/cursor.rs:161`) builds the keys: up or down and left or right on a
full-screen program, and one left or right key per cell across all rows between on the ordinary screen, which can be
hundreds. The first press of a double click takes this path before the second selects the word. On Linux the forcing key
is Shift, so there is no such clash.

The test `a_quick_alt_click_moves_the_programs_cursor` pins the gesture on an ordinary screen without mouse reporting.
Neither the specs nor the user docs mention the gesture.

Fix: do not move the cursor while the program has mouse reporting on; such a program can place its own cursor from a
click. Consider the same on the alternate screen, or waiting until a double click is ruled out.
`option-click-link-sends-arrow-keys.md` changes the same function for clicks on links; its fix does not reach this.
Verify with mouse reporting on and the Mac platform: a quick Option-click should send nothing.

Confidence: confirmed from source that the keys are sent. What a given agent does with them was not checked.

Suggested bucket: `high`. Input that the user did not type reaches a running agent, from the key Farhelm recommends. It
is not `highest`: a moved choice is visible and needs a further Enter to take effect, and a draft can be typed again.

Possible cover: none found.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
