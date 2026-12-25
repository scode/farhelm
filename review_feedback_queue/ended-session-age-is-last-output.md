# Nothing in the list says when a session ended; the age beside it is its last activity

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user returns on Monday to a session reading "Exited (code 1)" and "3d". The agent finished its last turn on Friday,
but it died this morning. The user concludes that it ended on Friday and looks for the cause in the wrong place. If a
machine restarted at seven and interrupted six sessions at once, each shows a different age, and nothing hints that they
ended together. The hover gives the last activity and the start, but no time of ending.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The row's age always comes from the session's last activity, whatever its status
(`crates/gui/farhelm-gui/src/session_list/row.rs:490-497`). The hover card has "Started" and "Last active" and no other
time (`crates/gui/farhelm-gui/src/session_list/summary.rs:221-230`). When a session exits, the supervisor publishes
activity it was holding back and does not date the exit itself (`crates/farhelm-supervisor/src/service/ticker.rs`,
`publish_held_for_ended`). A search of `crates/farhelm-supervisor/src/store.rs` and `crates/farhelm-proto/src/lib.rs` by
likely names found no field that holds the time of an ending.

To verify, end a session whose last activity is old and read its row and card.

Fix: record when an exit, an interruption or a failure was observed, and show it on the ended line or the card, for
example "Exited (code 1), 2m ago". For an ending that happened while Farhelm was not watching, the time can only be when
it was noticed, and the words should say that.

Confidence: confirmed from source. The absence of an end time rests on a search by likely names in those two files.

Suggested bucket: `other`. The present time is true, only easy to misread.

Possible cover: R-ECEWD and R-4WQD3 define the age as the last activity. They do not say anything about ended sessions,
so they specify the value without accepting this effect.
