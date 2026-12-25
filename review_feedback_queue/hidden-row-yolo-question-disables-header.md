# An open question on a session is hard to find or misnamed on its greyed buttons

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While a session has an open question about replacing it without approvals, its other buttons are unavailable, and their
help says "Wait for the current action on this session to finish." Nothing is running: only an answer frees them. The
question can also stand on a row that is scrolled out of view, or on several rows after a bulk Replace.

## Details

Bucket: `other`. The user is confused by unavailable actions. Nothing is lost.

These notes are what is left of an earlier finding, which plan `session-pane-cards-offer-help` fixed: a question whose
row the sidebar does not draw at all now shows at the open session. They were added after that finding had been triaged,
so no decision covers them.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds that the greyed buttons
mislead in more cases than a row that the filter hides. Their help says "Wait for the current action on this session to
finish." (`crates/gui/farhelm-gui/src/session_list/availability.rs:138`), while nothing is running and only an answer
frees them.

The other cases are these. The row is listed but scrolled out of view: R-1QBY8 now says that such a row keeps its
question. A bulk Replace can leave several rows with questions at once
(`crates/gui/farhelm-gui/src/session_list/replace.rs`). The recovery card's own Replace question holds the toolbar in
the same way (`refused` in `crates/gui/farhelm-gui/src/session_list/menu.rs`); there the question is in view, and only
the words are wrong.

Fix, as the reviewer proposed it: draw a row's question in the header or card whenever that session is open, whatever
the list shows, and give an open question its own reason, such as "Answer the question on this session first". The first
half would change R-1QBY8 as it now stands; the second stands alone. R-DEXZZ specifies that the actions are refused, not
these words.

Confidence: confirmed from source, not run.
