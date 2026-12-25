# A finished upload scrolls the terminal to the bottom and drops the selection

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user drops a large file on a terminal and, while it uploads, scrolls up to find a line to quote. The upload
finishes, its path is typed, and the terminal jumps to the bottom. The place is lost. If they were dragging over text at
that moment, the highlight disappears and nothing is copied, so the next paste puts in whatever was on the clipboard
before.

## Details

`attachment_uploaded` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1902`) sends the path with `send_user`
(`:1430`), which is meant for the user's own typing: it follows the view to the bottom and clears the selection. A drag
in progress then finds no selection, and `extend_selection` (`:4325`) ends it without copying.

Fix: type an upload's path with `send` (`:1418`), which leaves the view and the selection alone and is already used for
focus reports. A dictated prompt also takes this route, but there the user has just pressed Send. To verify, scroll
back, finish an upload, and check the scroll position and the selection.

Confidence: confirmed from source. Suggested bucket: `other`: it needs an upload slow enough to leave time for
scrolling, and the place can be found again.

Possible cover: R-FSQB0 (`CONTRACT/attachments.md`) says that an upload must not block the terminal and that the path
goes in at the cursor. It does not mention moving the view.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
