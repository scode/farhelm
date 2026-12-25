# A bulk action that skips a session erases the error already shown on it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Restart/Replace on several sessions leaves one of them with an error: the replacement was created, but the original
could not be removed. Before reading it, the user marks a wider selection and presses Resume for the suspended sandboxes
in it.

The session with the error isn't touched by Resume. Its message is still replaced, by one saying that Resume was
skipped. The user no longer knows that the earlier action half failed, or why there are now two copies of the session.
In the case of a quick failure the message was the only record.

## Details

`leave_line` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:197-216`) records a skipped session through
`Operations::note` or `Operations::skipped` (`crates/gui/farhelm-gui/src/operations.rs:1171` and `1198`). Both end in
`record_line` (line 1279), which replaces whatever the session showed. `skipped` keeps the earlier line only when it is
a Stop and suspend notice or an offer to suspend. An ordinary failure is replaced. The lines for sessions left out of a
bulk Stop, and the "not started" lines, take the same way.

The code avoids this in one other place. When a batch reserves a host's sessions, it checks all of them first, so that a
busy one can't erase an unrelated recovery offer.

How to verify: record a failure on an ordinary session in a test, then run a bulk Resume over it and a suspended
sandbox, and read the ordinary session's line.

Fix: keep an existing failure when the new line only says that nothing was done, or append the new line to it, as
already happens for the two protected kinds.

Possible cover: R-87FAP and R-BTHWQ ask for a reason on each skipped session. Neither mentions replacing an earlier
failure. The module documentation of `outcome.rs` says that a line stays until the session's next operation starts, and
a skip starts none.

Related: this review also reports that Resume and Suspend leave red lines on sessions they were never meant for. Leaving
no line there would remove the most common route to this loss, but not the one through sessions skipped for a good
reason.

Suggested bucket: other. It needs an unread failure followed by a wider bulk action. Confidence: confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
