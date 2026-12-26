# Resume or Suspend leaves red error lines on marked sessions it was never meant for

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user marks ten sessions, two of them in suspended sandboxes, and presses Resume. The two sandboxes resume. Each of the
other eight sessions gets a red line saying that Resume was skipped because the session doesn't run in its own sandbox
or container.

Nothing went wrong with those eight sessions and the user has nothing to fix. The red lines look like failures, can't be
dismissed, and stay until some other action runs on each session. They also hide the real failures among them. Suspend
does the same, even after its question has already listed the skipped sessions and the user has agreed.

## Details

`send_environments` (`crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:602-650`) calls
`DrawnEnvAction::explain` (lines 319-335), which writes a line for every row the action can't apply to. `leave_line`
(`crates/gui/farhelm-gui/src/session_list/bulk.rs:197-216`) passes it to `Operations::skipped`
(`crates/gui/farhelm-gui/src/operations.rs:1198`), which records it through `note` (line 1171) in the danger colour. A
line goes only when the session's next operation starts, when the session is forgotten, or when the connection to the
helm is reset. A successful operation does not remove it either (`settle`, line 1116).

The bar offers Suspend and Resume as soon as one marked session qualifies, so mixed selections are the ordinary case.
The test `mixed_resume_skips_without_asking` (`crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs:414`)
covers such a selection.

How to verify: mark one session of a suspended sandbox and one ordinary session, press Resume, and look at the ordinary
session's row once the sandbox has resumed.

Fix: leave no line on sessions the action could never apply to, or show one neutral summary such as "2 resumed, 8 don't
run in a sandbox or container". Keep red lines for sessions that should have qualified. After a question that already
listed the skipped sessions, don't repeat them on the rows.

Possible cover: R-BTHWQ says to resume immediately "explaining skips per row", and R-87FAP puts refusals on rows. They
ask for an explanation. Neither says that it is drawn as an error or accepts that it stays.

Suggested bucket: other. Nothing is lost, but it is noise in the place where failures are reported. Confidence:
confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
