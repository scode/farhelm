# A completed suspension hides that Stop and suspend never stopped the session

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If the sandbox goes to sleep while Farhelm checks activity and you move on, the session can still be running on resume
without any notice that Stop was skipped.

## Details

### Source from `bulk-actions/l4`

Change under review: 0334b0137ea0067bee5e0f6eaca1066f546fb3d3

Location: `crates/gui/farhelm-gui/src/session_list/environment.rs:817-823`

Confirmed the completed-state path. In crates/gui/farhelm-gui/src/session_list/environment.rs:496-540,625,653-664 the
unordered check retains the requested verb. Compare hosts/offers.rs:417-430,455-458 under the same src directory. A
suspended host is resumable and past the transition check. Trace an idle session with a shell tab requiring
confirmation, Skip off, focus moved as in session_list/environment_tests.rs:1452 and idle suspension completed before
the reply (R-AM9XZ, R-4EN7D). session_list/menu.rs:657-694 cannot open the question. environment.rs:817-823 treats
suspension as satisfying both verbs although no stop was sent. Compare R-V4P1S and spec-lore/HISTORY.md:1246-1256. Limit
silent success to plain Suspend and report the missed Stop without recommending another suspend. Extend
environment_tests.rs:1488 onward with the compound action.

Synthesis timing check: session_list/stop.rs:102-104 forces the tab question. The activity GET in
crates/farhelm-helm/src/sessions.rs:729-749 uses aggregate.rs:409-425 snapshots, distinct from manager.rs:7324-7334
observing a supervisor refresh for idle suspension. CONTRACT/environments-sandbox-sessions.md:485-496 permits idle
suspension here. ui_channel.rs:1080-1134 allows feed updates and explicitly flushes changes before the reply. An already
due automatic suspension can therefore become visible before the callback. This does not require two GUI seats.

Suggested bucket: other, narrow timing and missing feedback. Confidence: confirmed by source, no runtime observation.
Corrected rule attribution: CONTRACT/helm-connection.md:33-34 (R-97RYH) requires an outcome and only mentions a
connection reset as substitute. The suspended-host rationale is local to environment.rs:814-816.

Possible cover: none

Proposed drop: none
