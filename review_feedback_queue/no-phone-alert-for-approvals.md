# Phone alerts never cover Farhelm's own approval requests, although Settings says they cover approvals

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user turns on ntfy alerts, reads that they cover "questions and approvals" in their agents, leaves Farhelm open and
goes to lunch. An agent asks Farhelm for something that needs approval, such as starting a session on another host. A
card appears on the unattended screen with one chime. The phone stays silent. After nine minutes Farhelm refuses the
request and removes the card.

The user comes back to work that was refused or took another route, and nothing in the window says that a request came
and went. This is the one kind of wait that has a deadline and that only the user can end.

## Details

`approvals.rs` never queues an alert: `ask` inserts the pending entry and wakes the app
(`crates/farhelm-helm/src/approvals.rs`, about 505-560). The sender knows two kinds of alert, waiting and blocked
(`AlertKind`, `crates/farhelm-helm/src/ntfy.rs:424`). The limit is `APPROVAL_WAIT`
(`crates/farhelm-proto/src/approvals.rs:33`). On expiry only the agent is told (`approvals.rs`, `Ending::Expired`, about
616).

The misleading words come from `waiting_agents` (`crates/gui/farhelm-gui/src/settings/ntfy.rs:322`, text at 334), which
means the prompts inside an agent's own terminal. The Sounds card on the same page has a separate Approval request
switch, so one word means two things on one page. The website's ntfy section and its page on approving requests do not
mention the gap.

Fix: send an alert for a card that is still open after the grace period, withdrawn when it is answered, perhaps under
its own switch, and leave a notice when a card expires unanswered. At the least, say beside the waiting switch that
Farhelm's own approval requests send no alert.

Confidence: confirmed from source for the missing alert, the expiry and the words; not run. One premise is likely and
was not observed: an agent whose Farhelm command is held normally still reads as running on its own screen, so no
ordinary waiting alert goes out either. For Antigravity (Farhelm) that follows from R-E7RV8.

Suggested bucket: `high`: hours of an unattended agent's time in the situation the alerts exist for. `other` is
defensible, because the agent is told why and can ask again.

Possible cover: R-3CS6X (`CONTRACT/notifications-alerts.md`) says that no ntfy alerts are sent for Farhelm approval
cards. Its detail holds only `enforced_by: review`, with no reason and no acceptance. R-DKHMF sets the nine minutes.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
