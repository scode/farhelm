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

## Review through e9b79ca5 (warnings-1/l4)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

A skipped bulk action can wipe a session’s previous error or incomplete cleanup message from the row and open session
without the user dismissing it or starting work there.

Review report warnings-1/l4 on fc760a33ea4f10f342475306fd2eb60d4ea816f9

This commit specifies a new lifetime in CONTRACT/sessions-lifecycle.md:31-37 and
CONTRACT/sessions-delete.md:70-71,296-299. The existing skip path still contradicts it. Under
crates/gui/farhelm-gui/src/, session_list/bulk.rs:1398-1429,1438-1449 explains a skipped Stop on a session-owned
sandbox. operations.rs:1759-1785 preserves only tones that follow pushes (1148-1150). A normal failure gets replaced via
note, so session_list/outcome.rs:134-137 returns only the skip. Trace an ordinary refusal on a sandbox and a subsequent
mixed selection with an ordinary session. Keep the skip beside the failure as for waiting lines and cover this case.

Synthesis extension: A timely Stop with a tab cleanup problem goes through session_list/stop.rs:546-560 and
operations.rs:1662-1670 as Danger too. An ended Cursor session without a Restart offer can then be marked alongside a
restartable session. session_list/bulk.rs:910-919,2092-2124,229-248 replaces the earlier notice before confirmation
because Cursor needs an edit. Compare session_list/lifecycle_tests.rs:1999-2028 with
session_list/bulk_start_tests.rs:279-288. R-PHXYW preserves a bell copy but R-FYHV7 also requires the source line. This
is distinct from restart-1/l4 where no row survives and no skip is involved.

Suggested bucket: other. Loss of an error explanation, no user work lost.

Confidence: confirmed by source. session_list/environment_delete_tests.rs:964-982 shows a sandbox Delete refused with
Danger. session_list/bulk.rs:1621-1642 explains exclusions before even asking about the remaining targets.
session_list/bulk_tests.rs:4012-4054 documents the mixed selection. operations.rs:1594-1608,1962-1976 show the timely
refusal and overwrite. CONTRACT/session-list.md:493-496,580-590 requires reporting the skip but grants no exception for
losing the earlier failure. The changed lifetime promise exposes a pre-existing overwrite. Further check found the same
issue for delayed exclusions. session_list/bulk.rs:847-854,1899-1903 and operations.rs:2092-2108 remove ordinary
failures at reservation even when dispatch skips the target. Retain them through reservation too and clear when work
starts.

Possible cover: R-87FAP requires explaining skipped work.

Proposed drop: none
