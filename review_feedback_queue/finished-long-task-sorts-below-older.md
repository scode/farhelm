# Under Recently active, a long task that has just finished drops below sessions idle for hours

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts a big task at nine o'clock and then uses ten other sessions for short questions. At three the big task
finishes. Its session leaves the running ones at the top and lands below all ten, because their last work began after
nine. Its row says 1m while the rows above it say 2h to 5h. In a list called Recently active the user looks at the top
for what has just finished and does not find it, and in a long list it is out of view.

## Details

`sort_rows` (`crates/farhelm-helm/src/aggregate.rs:277-287`) puts running and waiting sessions first and orders both
groups by when the last piece of work began (`activity_order_key`). Finishing does not change that time. The age shown
in the row is a different one, the last activity. The menu does say "ordered by when work started"
(`crates/gui/farhelm-gui/src/session_list/order.rs:146`) and so does the user documentation, but the title that is
always visible says only "Recently active". No other order sorts by last activity.

Using the start of work keeps running rows still while output arrives. Once a session has stopped working, that reason
no longer applies.

Verify with a session that worked longer than the idle ones around it.

A fix keeps the present key for running and waiting sessions and orders the rest by when their work ended, one fixed
time per piece of work so that rows still do not jump. Putting finished sessions with unseen output first would also do.

Confidence: confirmed from source, not observed. How often the row ends up out of view depends on the list. Suggested
bucket: `other`; this is the default order and an everyday event, but the finishing sound and the blue mark for unseen
output help and nothing is lost.

Possible cover: R-9G8S1 ("Continued work in the same burst, a redraw of the same question, and completion do not advance
the key", in `CONTRACT/session-list.md`), R-PFCSP, R-NV3RZ and R-Y8AEH (`CONTRACT/session-status-row.md`) specify the
behavior on purpose. None says why finished work sorts by its start or calls the result accepted, so triage should
decide.

This comes from the whole-product user-experience review. Two reviewers reported it.
