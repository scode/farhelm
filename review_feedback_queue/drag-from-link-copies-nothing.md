# In an agent that uses the mouse, a drag that starts on a web address selects and copies nothing, with no hint

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A full-screen agent prints a pull request or sign-in address, and the user wants to copy it. They drag across it from
its first letter. Nothing is highlighted and nothing is copied, so the next paste is whatever was on the clipboard
before. A drag that starts anywhere else in the same agent is handled by the agent, or brings up a notice that explains
how to copy. Here there is silence, so the address looks impossible to copy.

## Details

With the default web link choice, a primary press on a web address under mouse reporting is withheld from the program
(`crates/gui/farhelm-gui/src/terminal/attached.rs:4240-4246`). The branch clears the selection and returns. It starts no
local selection, reports nothing, and does not arm the drag-copy notice. When the pointer has moved 4 pixels,
`link_press_moved` (2870) drops the click as well, so the release does nothing. The test
`a_withheld_press_on_a_web_link_never_raises_the_notice` pins this.

Fix: when a withheld press turns into a drag, start a local selection from the press position. The program never saw the
press, so nothing conflicts, and the release copies as any local selection does. The smaller alternative is to raise the
notice that says to hold Option (Shift on Linux).

Confidence: confirmed from source and the test named. Which agents use the mouse was not established here.

Suggested bucket: `high`. Copying an address out of an agent is common, starting at its first letter is the natural way,
and it fails without a word. `other` is arguable, because holding the forcing key works, as does starting the drag
beside the address in an agent that copies by itself.

Possible cover: R-TDWGH (a withheld press is withheld "with its release and drag") and R-FYYPX ("never raises" the
notice) specify this. The only reason given is that a program could open "a second browser tab from the same click",
which does not concern a drag. Neither accepts the lost selection. Both would need a sentence.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
