# Typing in a shell tab counts as answering the agent behind it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user gives an agent a task and works in a shell tab of the same session. The agent reports that it is blocked. The
session turns red in the list, but the user's next key in the shell removes the mark, and the phone alert is withdrawn
too. The user has not seen the agent, whose terminal is behind another tab, and nothing on that tab says that it is
waiting. The agent stays stuck until the user happens to look.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `high`. The call for help fails completely and without a sign in the situation shell tabs are made
for. It costs time and no work, and it needs an agent that reports itself blocked, so `other` is defensible.

The terminal relay passes every input frame it forwarded to `attention::terminal_input`, whichever terminal the socket
serves. Its comment says "A tab's input counts too, since a tab is part of the session"
(`crates/farhelm-helm/src/terminal.rs:680-688`). `terminal_input` (`crates/farhelm-helm/src/attention.rs:203`) notes
attention, which withdraws the session's alerts, and clears the blocked mark. It is never told which terminal it was. In
the app, any key, click or scroll in the pane counts in the same way for alerts
(`crates/gui/farhelm-gui/src/session_pane.rs`, `interacted`).

The waiting sound does not help either, because the open session is quiet while its window is active (R-KTGQA). The tab
strip draws only the words Agent or Shell (`crates/gui/farhelm-gui/src/terminal/set.rs:783`, `main_tab_words`, and
1861). The agent's reason appears only in the phone alert (R-8QPR7), which was withdrawn.

A question that Farhelm detects on the agent's screen keeps its red row (R-ECBZT). For it, only the sound and the phone
alert are lost.

Verify by reading these places. A helm test can attach to a tab of a blocked session, send a key and look at the mark.

Fix: count only input to the agent's own terminal for the mark and the alerts, and keep counting tab input for idle
suspension, which shares the function. Mark the Agent tab while its session waits and another tab is shown.

Confidence: confirmed from source. Possible cover: R-KAMR0 (`CONTRACT/session-status-row.md`) says the mark clears "when
the user types or pastes in its terminal" and R-8XZ82 (`CONTRACT/notifications-alerts.md`) says "typing into its
terminal". Neither mentions shell tabs or accepts this. Related: opening a waiting session can show a remembered shell
tab.
