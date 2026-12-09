# A switch made before the app's row shows a new wait or blocked report sends no attention

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

If a session starts waiting, or its agent reports itself blocked, and the user switches to it before the app has
received that change, the app tells the helm nothing. By the rules that switch should count: it should clear the blocked
mark and stop the pending phone alert. Instead the session turns red right after the user arrived, and the alert can
still go out.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### The app's waiting gate on the switch signal drops switches that R-8XZ82 and R-KAMR0 count, during the helm-to-app propagation window.

Reviewer record `c04/f2` (finding); location: crates/gui/farhelm-gui/src/session_list/selection.rs:333.

selection::switch_to (crates/gui/farhelm-gui/src/session_list/selection.rs:306-342) sends the switch attention only when
reads_waiting is true, judged by the app's own store row. R-KAMR0 (CONTRACT/session-status-row.md:547-559) clears the
mark when the user switches to the session in an active window, and R-8XZ82 (CONTRACT/notifications-alerts.md:244-248)
withholds the alert when the user switches to it in an active window. R-Q43TG (notifications-alerts summary line 56)
counts attention from the moment the wait or report began at the helm. The helm marks or sees the wait first and pushes
the row change afterwards, so for the push latency (normally short, longer under the load R-5M4P1's accepted gap
describes for the supervisor-to-helm leg, which this leg is not covered by) a helm-side wait exists while the app's row
does not read as waiting; a switch in that window qualifies under the rules but is dropped by the gate. R-B7W3Y's Why
(crates/gui/farhelm-gui/src/session_list/CONTRACT.md, the R-B7W3Y detail) says a switch to a row that does not read as
waiting "would withdraw nothing"; that is unsound in this window. The selection.rs module doc (lines 33-38) acknowledges
"A row that has not yet caught up with a wait the helm already saw is the one gap" and says the pane's interaction
signal covers it; that only covers a user who then presses a key, clicks or scrolls inside the session, and the
interaction kind does not clear the blocked mark at all (crates/farhelm-helm/src/attention.rs:31-33: "A switch clears
the session's blocked mark; an interaction does not"), so a user who switches and just reads the agent's message gets
the red mark and the alert. No spec rule accepts the gap. Verify by reading switch_to/reads_waiting and the helm's
attention route, which needs no GUI waiting state to act correctly (it clears only an existing mark and withdraws only
alerts begun before the attention). Fix options: always send the switch signal for a user switch (the helm route is
cheap and bumps no revision when nothing changes, attention.rs:43-44), or keep the gate and add the gap to R-B7W3Y as an
accepted gap with its reason.

Reviewer's suggested bucket: other. A narrow timing window (the push latency) with a recoverable consequence (one extra
alert, a mark cleared by the next switch or keystroke); not high because nothing is lost and the window is usually
sub-second.

Confidence: likely; the code path and rule conflict are confirmed from source, the unverified premise is how long the
helm-to-app push latency is in practice (the window's width).

proposed_drop: none

possible_cover: none known; the code comment at selection.rs:37-38 acknowledges the gap but no spec rule accepts it.
