# A session's red error line outlives the problem and cannot be dismissed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Restart on a slow host takes 25 seconds. After 20, the session's row and the top of the open session say in red that
the host did not answer, that the request is still being carried out, and that the session list will show its result.
Five seconds later the agent is running, and the user goes on working under that red line for hours. The same happens
when an action is refused because a host is disconnected and the host then comes back.

The line has no close button. To get rid of it, the user must happen to start another action on that session, such as
pinning or renaming it.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

A refusal is stored as a failure under the session's key (`crates/gui/farhelm-gui/src/operations.rs:1144-1156`). It
leaves only when another action starts or holds that key, when code calls `forget` (:1328), or when the connection to
the helm resets. The three places that draw it, `crates/gui/farhelm-gui/src/session_list/outcome.rs:134`, :233 and :243,
offer no way to dismiss it.

The timeout is worse than an ordinary refusal, because it is not a failure. The helm's text
(`crates/farhelm-helm/src/sessions.rs:3975`) says that the request is still being carried out. Restart, Rename and
Replace handle that reply like any other refusal, so it is drawn in the danger colour and is not removed when the pushed
session state shows the result. The code for bulk environment actions already treats the same reply as routine
(`crates/gui/farhelm-gui/src/session_list/bulk_environment/dispatch.rs:125-131`).

To verify, answer a Restart with the helm's 504 in the tests, push a running row, and look at the row's line.

Fix: add a control that dismisses the line. Show a timeout as a neutral notice, and remove it when the session's state
shows that the action finished.

Confidence: confirmed from source for the line's lifetime, the missing control and the handling of the timeout.

Suggested bucket: `other`. `high` can be argued, because the line also stands across the open session, where the user
works.

Possible cover: R-FYHV7 says that a failure shows on the source row and at the top when the session is reopened. It
protects the result from being lost and does not say that the line may not be dismissed or must outlive the problem.
`cancelled-rename-leaves-unlabelled-error.md` is one narrow route to such a line, with a fix of its own.

The line also stands above the terminal of the open session (`header_lines`,
`crates/gui/farhelm-gui/src/session_pane/header.rs:680-707`) and in the session's menu (`menu_line` in
`session_list/outcome.rs`). A Dismiss control should call `Operations::forget`
(`crates/gui/farhelm-gui/src/operations.rs:1328`) from the row and from the pane, be reachable by keyboard, and send
focus home when it held it.

The line carries no time, so it reads as a current problem. Showing when the action failed would help. A refusal that
was caused by the host's state could be cleared once that host is connected again.

R-5ZTSZ wants a failed Delete's reason to stay visible, and R-0GZCQ wants failures shown. Neither says that the user may
not close the line. A decision recorded in `TRIAGE_OUTCOMES.md` states the principle "A message is tied to what it is
about and goes away with it." The special case of a line that turns false after 20 seconds is in
`timed-out-action-line-never-settles.md`.
