# The approval shortcut inside a waiting session fails to withdraw its pending ntfy alert

Reviewed commit: e534f39ac5d74f08ca438145ba6a9daa364e93b5

## TLDR

An alert can still arrive after the user presses the approval shortcut in the active terminal while it shows as waiting,
even if there is no approval to focus.

## Details

Review agent-3/l10 at e534f39ac5d74f08ca438145ba6a9daa364e93b5

Closing the lead because vendor/gpui/src/window.rs:7402-7420,7488,7830-7840 dispatches a consumed binding before key
capture and returns. Under crates/gui/farhelm-gui/src, actions.rs:599,1314 binds the shortcut and main_view.rs:492-497
consumes it. The press misses session_pane.rs:1510-1513,1201-1211 and sends no terminal input
(terminal/set/tests.rs:959-983). actions.rs:742-749 compensates for Sessions and Settings only. R-0Y33Y and
CONTRACT/notifications-alerts.md:285-297,333-339 count a press inside the open waiting pane, independently of the action
destination. Include FocusApprovalCard in that fresh-press branch using the existing origin check at actions.rs:798-802.
Extend session_pane/interaction_tests.rs with a terminal focused before waiting begins, then the shortcut alone during
grace with and without a card. Expect one interaction for that session and none from the sidebar.

Suggested bucket: other, a stray alert when this is the only interaction. Confidence: confirmed by source only.

Possible coverage: none
