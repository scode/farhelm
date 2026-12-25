# New terminal output moves the text away while the user is selecting it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A build or an agent is printing in a terminal, and the user drags over an error message to copy it. New lines push the
message up while the button is held. The next small movement extends the selection to whatever is now under the pointer,
and letting go puts those lines on the clipboard in place of what was there. Scrolling up a little first prevents it,
which nothing suggests.

## Details

The view follows live output until the user scrolls (`crates/gui/farhelm-grid-model/src/viewport.rs:32-57`). `sync`
(`crates/gui/farhelm-gui/src/terminal.rs:606-638`) trims the selection as history goes but does not hold the view during
a drag. The selection's start stays on its text. Its end is taken from the row under the pointer at each movement
(`extend_selection`, `crates/gui/farhelm-gui/src/terminal/attached.rs:4325-4367`), and `end_selection` copies on every
release.

To verify, start a drag in the attached terminal's tests, feed lines, move the pointer within the same cell and release.
A fix anchors the view when a drag starts at the bottom and follows again after the release. A click that selects
nothing must not leave the view anchored. This does not concern programs that take the mouse themselves.

`following-moves-text-during-drag` from this review is the same behavior in a chat transcript. The code differs, but
both should be decided alike.

Confidence: confirmed from source. Many terminals behave this way, so triage may see it as expected. Suggested bucket:
`other`, because the highlight shows what is selected and a second try works.

Possible cover: R-TASG4 (`CONTRACT/terminal-links.md`) specifies that every completed selection copies. No rule mentions
output during a drag.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
