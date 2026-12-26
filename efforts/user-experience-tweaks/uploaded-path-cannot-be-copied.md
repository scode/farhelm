# When a file uploads but its path is not inserted, the path shown cannot be copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A file finishes uploading while the terminal is reconnecting. Farhelm does not type the path and shows a message
instead: the file was uploaded to a long path on the host, the terminal wasn't ready for input, so the path wasn't
inserted. A moment later the terminal works again, but nothing inserts the path. It cannot be selected or copied,
because a drag selects the terminal text underneath. The user has to retype a path with a long identifier in it, or
upload the file again and leave a second copy. Pasting anything else removes the message.

## Details

`attachment_uploaded` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1902`) calls `Attachments::not_typed`
(`crates/gui/farhelm-gui/src/terminal/attachments.rs:1040`) when the terminal cannot take input or a dictated prompt
must not be typed. The line is part of `strip` (`:317`), which has no listener. The comment on `LANDED_NOT_TYPED`
(`:291-295`) says that the strip's text cannot be selected. `live` does not insert the path later, and `attach` (`:846`)
clears the line on the next paste or drop.

`plans/queue/files-arrive-whole.md` makes this line more common: its PR 2 shows it when the program ended during the
upload, and its PR 3 when the agent is waiting for an answer. Neither adds a way to use the path. PR 1 keeps the line
when a later drop is refused, but an accepted one still replaces it.

Fix: an Insert path action, enabled once the terminal can take input, and a Copy path action, on that line, and keep the
line until it is used or dismissed. To verify, finish an upload while the link is down, reconnect, and try to use the
path; `an_upload_that_lands_with_no_live_terminal_shows_its_path` pins that nothing is typed.

Confidence: confirmed from source. Suggested bucket: `other`, because the file is safe on the host and can be attached
again. For a dictated prompt the recording is on the host at the shown path, and `plans/queue/keep-dictated-speech.md`
keeps it until it is delivered, so the harder case is planned.

Possible cover: R-D30DP says to show the uploaded path in the strip for dictation, and R-FSQB0 says when a path is
inserted. Neither says that a path nobody can copy is accepted.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
