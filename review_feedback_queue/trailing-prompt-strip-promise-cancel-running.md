# The prompt strip can promise to cancel the running turn when Escape will take back a follow-up instead

Reviewed commit: c664df93f8ccc23f61b7992cc5199504a06aba34

## TLDR

Following the on-screen Escape hint while a message is sending can bring the message back and leave the visible turn
running.

## Details

Review messages-4/l6 at c664df93f8ccc23f61b7992cc5199504a06aba34

Source only. The hint predates this change (4ff3326440). #6770 makes the press actively retract a waiting send. At
crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:1299-1329 a wide editor with no settings, picked command,
listed queue, menu or form shows “Esc cancels the turn” during a non-steering turn. It never checks sends in progress. A
follow-up can wait behind a cancellation or permission request (view.rs:4620-4631 and
crates/farhelm-supervisor/src/direct_agent/acp.rs:3539-3564). Before its queue listing reaches the viewer,
view.rs:5060-5084 and acp.rs:3685-3695 take that message back without stopping the turn. Compare the turn hint assertion
at tests.rs:16564-16582 to the pending send at :3775-3789. Omit the cancel clause while sending_newest is present,
retaining the Enter hint under R-P8XKC and the Escape priority under R-DBDAA.

Suggested bucket: other, misleading instruction in a limited state. Confidence: confirmed from source for the
no-settings case.

Possible coverage: none
