# "Saved to …" disappears after five seconds and offers no way to reach the file

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user clicks a large file on a remote host and turns to their browser while it downloads. The download finishes, and
"Saved to …/report (1).pdf" shows for five seconds in a window nobody is looking at. When they come back the line is
blank, just as if nothing had been started. They have to search Downloads, or click again and get a second copy.

While the line is up it does not help much either. Clicking it does nothing, there is no way to open the file or show it
in its folder, and the path cannot be selected or copied.

## Details

`SUCCESS_SHOWN` is five seconds (`crates/gui/farhelm-gui/src/terminal/files/download.rs:40`). `show` (`:184`) starts the
timer when the outcome arrives and does not look at whether the window is active. `saved` (`:145`) builds plain text and
`status_line` (`:247-254`) takes no pointer. No other surface records the path. A failure stays until the next press, so
a blank line does mean success, but nothing tells the user that.

`plans/queue/files-arrive-whole.md`, PR 10, fixes the case in which the user moved to another session or tab: a lasting
notice then names the file. A save that ends in the terminal still on screen keeps the five-second line, so a user in
another application still misses it.

Fix: start the fade when the user is back in the window, or keep the line of a save that ran for more than a few seconds
until the next press. Add a control that shows the file in Finder or the file manager, and use the same control in the
notice the plan adds. To verify, finish a save while the window is inactive and advance five seconds.

Confidence: confirmed from source. Suggested bucket: `other`, because the file is in Downloads and can be found.

Possible cover: R-9XT34 (`CONTRACT/file-links.md`) says that a success fades after a few seconds, with no reason in its
detail. R-M10FN says that the app shows where the file went. Neither accepts the result being missed.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
