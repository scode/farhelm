# The question before a bulk Delete doesn't say that one of the sessions is still running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user marks 25 finished sessions to clean up and catches one that is still working. They press Delete and see "Delete
25 sessions?" with the first few rows, all of them ended. The working one is in row 17, below the visible part.

Everything in view matches what they meant, so they press Enter, and that agent is killed. The question appeared only
because of that one session. Its title and buttons don't say so, and for 25 ended sessions no question would have come
at all.

## Details

The title, the answer and its help are made from the number of sessions alone (`words`,
`crates/gui/farhelm-gui/src/session_list/bulk.rs:1548`), except when a whole sandbox or container would go.
`Rows::render` (lines 1625-1698) draws the sessions in list order with equal weight, each with status, title, host and
consequence, and the body scrolls. The keyboard focus starts on the confirming button unless a whole environment would
go (`question`, about line 1593). `bulk_lifecycle` (lines 1043-1098) knows which sessions made it ask and doesn't pass
that on. Bulk Stop has the same layout when an open tab makes it ask.

How to verify: mark enough ended sessions to overflow the question, plus one running session near the end of the list,
and press Delete.

Fix: say it above the rows, for example "1 session is still running", and list the sessions that made it ask first.

Possible cover: R-MVW5B asks for one row per session with what the action will do, and R-16YDR gives the list its
keyboard scrolling. Neither mentions a summary or the order. The review filter "Dialog explanations out of view but
reachable by scrolling" comes close. It fits poorly here, because nothing in view tells the user that there is a warning
to scroll to.

Suggested bucket: high. An agent's work is ended by a confirmation that didn't show the risk. It would be highest if the
row's own text further down does not count as telling the user. Confidence: confirmed from source. How many rows fit
depends on the window's height and was not measured.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
