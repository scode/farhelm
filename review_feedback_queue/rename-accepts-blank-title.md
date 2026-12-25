# Rename accepts an empty title and leaves a session with no name anywhere

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens Rename, clears the field, perhaps expecting the default name to come back, and presses Enter. The dialog
closes as if all went well. The session's row now has marks and an age but no name. Its Stop, Replace and Delete
questions show "" where the name belongs, and a screen reader hears "Session actions for" with nothing after it. The
naming dialog after a quick launch starts with the whole name selected, so one Backspace and Enter gives the same
result.

Two such sessions can be told apart only by folder and host, which compact rows hide.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The editor sends the field as typed, and its docs call an empty title a legal rename
(`crates/gui/farhelm-gui/src/session_list/rename.rs:23-24` and `command`). The supervisor keeps an explicitly empty
title for ordinary sessions (`crates/farhelm-supervisor/src/service/core.rs:10154-10160`). The row builds its title from
the stored value with no fallback (`crates/gui/farhelm-gui/src/session_list/row.rs:300`), the menu button's name does
the same (`crates/gui/farhelm-gui/src/session_list/menu.rs:944`), and the questions quote it
(`crates/gui/farhelm-gui/src/session_list/delete.rs:166-196`,
`crates/gui/farhelm-gui/src/session_list/replace.rs:198-203`).

Neighbouring fields behave differently. The launcher treats a blank name as no name and lets Farhelm choose one, and a
session group refuses a blank name in this same dialog.

To verify, save an empty draft in the editor's tests and read the row's title and the Delete question.

Fix: treat a blank rename as a request for the automatic name, or refuse it in the editor with a short reason. Drawing a
placeholder such as "Untitled" would also repair sessions that already have a blank title.

Confidence: confirmed from source.

Suggested bucket: `other`. The user brought it about and can rename again.

Possible cover: R-EGXWB refuses only control characters. R-MB1V6 says a title is optional and generated when omitted,
which suggests that a session should always have one. The end-to-end test that pins the acceptance of an empty title
says the request is legal and does not discuss what the user then sees.
