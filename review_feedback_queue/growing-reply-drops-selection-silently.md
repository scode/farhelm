# Selecting text the agent is still writing loses the selection and copies nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An answer is streaming in and you drag from its first line to its newest one to copy what is there so far. More words
arrive on that last line. The highlight disappears under the pointer, moving on does not bring it back, and releasing
copies nothing. No message says so. You paste and get something you copied earlier.

## Details

`refresh_rows` runs on every draw and compares the selected rows with the new ones
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:6176-6195`). If any selected row differs, or a row above changed in
more than a work heading, it sets the selection to nothing. A reply line that gained text differs. The drag in progress
uses the same field, so afterwards `select_over` (`view.rs:6047`) and `select_end` (`view.rs:6080`) return at once. A
finished highlight goes the same way when a line it covers grows, and a later copy key then does nothing.

Verify: press on the first line of a streaming reply, drag to its last line, let more text arrive, release, and read the
clipboard. `a_selection_goes_when_the_rows_above_it_change` (`tests.rs:10963`) pins the case of a changed row above.
Fix: keep a selection whose rows are the same ones with more text, and follow rows by identity when those above move.

Suggested bucket: `other`. Trying again once the text settles works. Confidence: confirmed from source.

Possible cover: R-NZ6AQ and R-9AFFA specify the drop. The reason given, that the indexes could then name other rows,
does not apply to a row that only grew.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
