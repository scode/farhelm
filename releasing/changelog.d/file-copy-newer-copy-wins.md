---
kind: fixed
---

In the desktop app, a Shift-Cmd-click copy of a file from the terminal no longer replaces something you copied in
Farhelm while the file was still loading. The newer copy stays on the clipboard, and the terminal says the file's copy
was skipped.

Context for curation: "something you copied" covers selecting terminal text, Cmd+C in a terminal or a text field, the
copy buttons, and a program in the terminal setting the clipboard. Copies made in other apps while the file loads are
not noticed, so the file still lands over those. Starting a second file copy, in the same terminal or another, also
cancels the first, unless that second copy is refused at once (a file over 10 MB, or an image on Linux); before, such a
refused copy in the same terminal cancelled the first and left nothing on the clipboard. Large files on remote hosts
were the likely way to hit this, since only a read that takes a while leaves time to copy something else.

The skipped status reads "Copy skipped: a newer copy was started". A second file copy counts at its click, even if it
then fails and puts nothing on the clipboard, so the message claims only that a newer copy began; an earlier wording,
"something newer was copied", was false in that case and never reached a stable release.
