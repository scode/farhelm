# Pressing the marked bar's Stop twice says the Stop was not started

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user marks four sessions and double-clicks Stop, or presses it again because nothing seems to happen. The first press
starts the Stops. The second writes a red line on all four sessions saying that Stop was not started because another
operation was in progress, and to try again. That other operation is the first press.

The sessions stop as asked. On each host, the session that was being stopped at that moment keeps the red line
afterwards, so Farhelm goes on saying that a Stop which worked never started.

## Details

The second press reaches `run_batch` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:1170-1215`). Every session that
is queued or being stopped counts as busy, so each gets the "not started" line (about line 1192). A queued session loses
it when its own turn starts. The one already being stopped keeps it, because a successful operation clears no line
(`Operations::settle`, `crates/gui/farhelm-gui/src/operations.rs:1116`), and the documentation of `Operations::note`
(line 1171) warns that such a note outlives the work.

Nothing filters the second click: the bar's Stop isn't limited to the first click of a double-click
(`crates/gui/farhelm-gui/src/session_list/marking.rs:938-953`). Restart/Replace already handles this case by skipping
sessions that are doing the same thing (`bulk_start`, `bulk.rs`, about line 1409).

How to verify: extend a test in `bulk_tests.rs` that presses twice so that it uses Stop, let the first Stop succeed, and
look for the line. The existing second-press test uses Delete, where the row usually disappears afterwards.

Fix: treat a session that is already doing the requested action as accepted, with no line, for Stop and Delete as for
Restart/Replace.

Possible cover: R-87FAP gives each refused session the ordinary "not started" message. It does not discuss repeating the
same action. The plan `questions-need-a-fresh-click` deals with double-clicks that answer a question, which this button
doesn't open.

Suggested bucket: other. The line is false and stays, but the session's own status shows that it stopped. Confidence:
confirmed from source. The double-click itself was not observed.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
