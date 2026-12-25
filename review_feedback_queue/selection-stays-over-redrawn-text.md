# After a program redraws the screen, the highlight covers other text and the copy key copies that

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Mac, the user selects an error message in a full-screen program that is still updating. Letting go of the button
copies it. Out of habit they also press Cmd+C a moment later. By then the program has redrawn its screen, the highlight
sits on other lines, and Cmd+C replaces the right text on the clipboard with those lines. They find out when they paste.

## Details

`TerminalView::sync` (`crates/gui/farhelm-gui/src/terminal.rs:606-618`) clears the selection on a reset (a resize, a
history reset or a switch of screens) and otherwise only trims lines dropped from history. The rows that changed are in
the damage it handles and are not compared with the selection. `selected_text` (851) reads the model's current text, and
`copy_selection` (`crates/gui/farhelm-gui/src/terminal/attached.rs:4515`) writes that to the clipboard.

Lines that scroll into history keep their numbers, so ordinary shell output is not affected. The cases are full-screen
programs and the part of the screen that an agent redraws in place. Output that arrives during a drag has the same
effect on the text copied at release.

Fix: drop the highlight when the text of a selected row changes, or have the copy key copy the text captured at the
release. The first is easier to understand on screen. The comparison must be of text, because agents repaint unchanged
rows all the time.

Confidence: confirmed from source.

Suggested bucket: `other`. The copy made at release is right, and the highlight visibly covers other text.

Possible cover: none. `cleared-scrollback-moves-selection.md` has a similar effect from another cause, and its fix does
not reach this.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
