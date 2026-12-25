# Trash refuses to delete a folder because of a session it does not name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts a shell session in a trashed folder to copy work out, then stops it. A week later they press Delete in
Trash and read "folder left untouched: a session uses this archive or a folder inside it". Nothing is running, so the
message looks wrong. The stopped session is the reason and must be deleted first, but the message says neither that nor
which session it is.

## Details

`guard_session_paths` (`crates/farhelm-supervisor/src/checkout_trash.rs:817-836`) gets a list of folders without titles
and returns one fixed sentence. Stopped sessions count on purpose, because Restart uses their folder again (`R-NN29A`).
The app shows the words as sent. The related message "a session still references this retired checkout" has the same
gap. The dialog itself never says "archive".

A fix carries the session's title with its folder and says, for example: "The stopped session 'copy work' still uses
this folder. Delete that session first."

Confidence: confirmed from source.

Suggested bucket: `other`. The work is safe, and the session can be found with effort.

Possible cover: `R-RXSFZ` and `R-NN29A` specify the refusal, not its words. `R-0GZCQ` asks for actionable errors.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
