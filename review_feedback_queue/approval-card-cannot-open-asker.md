# An approval card names the session that asks but does not lead to it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A card appears: the session "fix tests" on some host asks to delete another session. Before answering, the user wants to
read what that agent has been doing. Clicking the session's name on the card does nothing. The card offers to copy its
ID, but pasting the ID into the quick switcher finds nothing. No row in the session list is marked as waiting for an
answer. The user looks for the session by title, and if two have similar titles they open each one, while the request's
nine minutes run.

## Details

Bucket: `other`. A detour at the moment when the user should be checking. The session can be found by hand.

`from_line` (`crates/gui/farhelm-gui/src/approvals/card.rs:263-345`) draws the host, the title and the short ID as
labels. Copy ID is its only control. The quick switcher ranks by title, host name and folder
(`session_list/quick_switcher.rs:333-357`) and not by ID. A search of `session_list` finds nothing that reads waiting
requests.

A fix makes the title open the asking session and leaves the card up. Marking the row while a request waits, and
matching a pasted ID in the quick switcher, would help too. Opening the session is of limited use while the card covers
its terminal (`approval-card-cannot-be-folded`).

Confidence: confirmed from source. That the list has no mark rests on a text search.

Coverage: `R-3PVQA` specifies the From line and Copy ID, and `R-FAE6X` that the card names the session. Neither says why
it cannot be opened.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
