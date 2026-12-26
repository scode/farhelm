# Sessions waiting for their turn in a bulk Restart/Replace look as if nothing happened

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host reboots, and the user marks its ten sessions and presses Restart/Replace. Farhelm restarts them one after
another. The first one says that it is restarting. The other nine look exactly as before.

If each takes some seconds, the last ones wait a minute or more without any sign. The user can't tell that they are
queued. Pressing Restart/Replace again does nothing, and a waiting session's own actions are greyed out with "Wait for
the current action on this session to finish", although no action is shown on it.

## Details

Every accepted session is held at the press (`hold`, `crates/gui/farhelm-gui/src/session_list/bulk.rs:425-441`), and
`advance` (lines 1257-1325) sends one per host at a time. The only sign of a Restart or Replace is `row_wait_line`
(`crates/gui/farhelm-gui/src/session_list/outcome.rs`, about line 413). It needs a clock, which starts when the
session's own request is sent, and `hold` removes any clock. `crates/gui/farhelm-gui/src/session_list/row.rs` draws
other signs only for Stop (lines 331 and 415) and Delete (line 444), and those do cover queued sessions. The greyed
actions come from `Blocker::Busy` (`crates/gui/farhelm-gui/src/session_list/availability.rs:138`).

The test `a_second_press_leaves_the_rows_already_starting_alone`
(`crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs:958`) asserts that the waiting session has no line. The
module documentation of `bulk.rs` says that the hold exists "so the row shows that work pending", which is not true for
these two actions.

How to verify: mark two ended sessions of one host, press Restart/Replace, leave the first request unanswered, and look
at the second row.

Fix: draw "Waiting to restart" or "Waiting to be replaced" on a held session. A count of what is left in the bar would
help too, as would a way to cancel the sessions not yet sent.

Possible cover: R-7VQSH says that accepted queued sessions "remain pending until their completions finish", and R-E517W
promises "the ordinary progress". Neither says that a waiting session looks untouched. R-YRP81 specifies only the pace.

Suggested bucket: high. The button exists for bringing a whole host back, and then most sessions are in this state. One
of the two reviewers who found it suggested other, because nothing is lost and the queue finishes by itself. Confidence:
confirmed from source and the test.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
