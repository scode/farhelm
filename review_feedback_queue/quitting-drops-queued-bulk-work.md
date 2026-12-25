# Quitting Farhelm during a bulk Stop or Delete drops the sessions still waiting their turn

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

At the end of the day a user marks fifteen sessions on a slow remote host, confirms Stop, sees the first one react, and
quits Farhelm. Quitting is normally harmless, because sessions and requests already accepted carry on without the app.

Here only the sessions already sent are stopped. The others were waiting in the window and are forgotten, so their
agents run on overnight. Nothing asks before the app quits, and at the next start no mark, message or notice mentions
it.

## Details

`run_batch` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:1170-1215`) puts the sessions in a queue per host, and
`advance` (lines 1257-1325) sends the next one only when the last has finished. The queues live in the window. A comment
in `advance` says "A window that has gone takes its queues with it." Closing the main window quits the app
(`crates/gui/farhelm-gui/src/desktop.rs:85`), and the quit handler (`crates/gui/farhelm-gui/src/bootstrap.rs:404-413`)
stops only the audio recorder and checks for no unfinished work.

A reset of the connection to the helm drops the queues too. There a banner says "Anything you did right before may or
may not have gone through." It does not suggest that a batch confirmed a minute earlier has stopped halfway.

How to verify: read `advance` and the quit handler together.

Fix: ask before quitting while a confirmed batch still has sessions waiting, or hand the helm the whole list at once.
After a reset, say how many sessions were not sent.

Possible cover: R-KD04V says that a reset starts everything over, and R-97RYH makes the general banner the report after
one. Neither mentions queued bulk work or quitting. R-S6GA7 protects only work that a server has accepted, which these
sessions are not.

Suggested bucket: other. It needs a slow host or many sessions on one host, and quitting within that time. When it
happens, agents the user believes stopped go on working. Confidence: confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
