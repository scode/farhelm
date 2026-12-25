# No filter shows only ended or interrupted sessions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A machine with a dozen sessions restarts, and the user wants the interrupted ones back. Or, after some weeks, they want
to delete everything that has finished. Marking many sessions and pressing Restart/Replace or Delete is made for this,
but no filter lists only sessions that have ended. They appear only under All, mixed with idle ones, and no sort order
separates them. The user reads and marks each row by itself. A Shift click range easily takes in sessions that had
finished long ago, and Restart/Replace starts those again without asking.

## Details

The four choices are fixed in `crates/gui/farhelm-gui/src/session_list/filters.rs:95-150`. The helm compares one exact
status word (`crates/farhelm-helm/src/store.rs:2478-2499`), so it can already list exited or interrupted sessions, but
the app never asks for them. Under the default order, idle and ended sessions share one group
(`crates/farhelm-helm/src/aggregate.rs:249-287`).

Verify with a list that mixes idle, exited and interrupted sessions.

A fix adds a choice such as Ended that matches stopped, exited, interrupted and failed sessions, the set that
Restart/Replace already uses. The helm's filter needs a word for that set. A command that marks all interrupted sessions
would serve the restart case.

Confidence: confirmed that the choice is missing. How many ended sessions people keep is a judgment. Suggested bucket:
`other`; everything can be done by hand.

Possible cover: R-9MZAJ and R-0BYNZ (`CONTRACT/session-list.md`) list the four choices and say that ended sessions
appear only under All. Neither gives a reason.

This comes from the whole-product user-experience review. Two reviewers reported it.
