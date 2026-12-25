# On Linux, a second Shift-drag in an agent that uses the mouse extends the first selection

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In an agent that uses the mouse, Farhelm tells Linux users to hold Shift while dragging to copy text. Someone does that
for a branch name, then holds Shift and drags over a commit id three lines below. Instead of a new selection, the
highlight runs from the start of the branch name to the end of the second drag, and that whole block goes to the
clipboard. Trying again extends it again. Unless they look at the highlight, the next paste is wrong.

## Details

On Linux the key that forces a local selection under mouse reporting is Shift (`SelectionModifier::for_platform`,
`crates/gui/farhelm-gui/src/terminal.rs:83`, R-D132T). `crates/gui/farhelm-gui/src/terminal/attached.rs:4239` lets such
a press through to local selection. The branch at 4291-4301 then extends the existing selection whenever Shift is held
and that selection is linear and not empty. It does not ask whether Shift was held to force the selection. The release
copies the result.

A finished selection stays until input reaches the program (a key, a wheel turn, or a plain click that is reported), or
a resize or reset. Copying two things in a row, or switching to another window with the keyboard and back, leaves it in
place. On a Mac, Option forces and Shift extends, so there is no clash.

The test `under_mouse_reporting_only_the_forcing_modifier_selects` makes one forced drag. No test makes two in a row. To
verify, add a second forced drag on Linux and check the clipboard.

Fix: when the program has mouse reporting on and Shift is the forcing key, let the press always start a new selection.
From memory, xterm.js does the same and extends only while mouse reporting is off; this was not checked.

Confidence: confirmed from source. Which agents use the mouse is not recorded in the repository.

Suggested bucket: `high`. It puts the wrong text on the clipboard on every second copy made the way Farhelm recommends.
`other` is arguable, because only Linux is affected and the highlight shows it.

Possible cover: none found. R-D132T makes Shift the forcing key and does not mention extending.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
