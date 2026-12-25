# Pressing Replace again after its 20-second timeout can start two new agents

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a slow host, Replace shows a red message after 20 seconds saying that the host did not answer and the request is
still being carried out. The old session is still in the list and its Replace button works again. A user who takes the
red line for a failure presses it again. When the host catches up, both requests create a session. The user then has two
running agents with the same title in the same folder, both able to edit the same files, and nothing explains why there
are two or says that one is extra.

## Details

- The 504 settles the operation, which frees the session for its next action
  (`crates/gui/farhelm-gui/src/operations.rs:1098-1161`).
- The Replace request carries no retry key (`crates/gui/farhelm-gui/src/session_list/replace.rs` module docs, "No retry
  key").
- `replace_session_inner` (`crates/farhelm-helm/src/sessions.rs:5004` on) reads the host's list, finds the source still
  there and creates. Nothing marks a session as being replaced, in the helm or on the host. The host takes its
  per-session lock for each step only.
- The timeout's words (3969-3981) do not advise against trying again.

Because the replacement is created before the source is deleted, the time in which a second press creates a second
session lasts until the first request's deletion is done.

A fix has the helm refuse a second Replace of a source while the task of the first still runs, saying "A Replace of this
session is still running". It already holds that task after the reply bound. Keeping the button waiting in the app, as
`slow-replace-opens-another-session.md` suggests, would prevent the ordinary case too.

Confidence: confirmed from source for the path, not observed. The unverified premise is how often a second press falls
into that window. Suggested bucket: other, because it needs a host slower than 20 seconds and a second press, and the
extra session can be deleted.

What may cover it: the comment on `HOST_REPLY_BOUND` (`sessions.rs:3888-3897`) says that a resent Replace "may leave a
duplicate replacement. That risk is accepted rather than guarded here". That is a code comment, and no rule says it.
R-8BYNK and R-B403W accept duplicates only around a reset of the window's connection. The false sentence "both sessions
still exist", which the second request can end with, is already recorded in
`replace-says-deleted-source-still-exists.md`. This came from the whole-product user-experience review.
