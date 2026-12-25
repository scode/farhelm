# A prompt that never reached the agent is reported only in its own session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You send "run the migration tests and fix what fails" to one session and go straight to another. At that moment the
laptop loses its network. After the reconnect Farhelm finds that the prompt never arrived. It rightly doesn't send it
again, and holds the text for the next time you open that session. But the session list shows the session as idle,
exactly as after finished work. An hour later you open it and find the prompt back in the editor and nothing done.

## Details

The session pane keeps the view of a session you left while a prompt is unsettled
(`crates/gui/farhelm-gui/src/session_pane.rs:655-717`), so the app does learn the outcome. `holds_submitted_work` and
`names_unsent_work` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:2686-2729`) say exactly that a prompt is
outstanding or came back, and only the pane reads them, to decide whether to keep the view. Nothing in the session list,
the window's notices or the notifications does.

To verify: send a prompt, switch sessions, cut the connection before the prompt is confirmed, restore it, and look at
the list. A fix could mark the session's row while it holds a prompt that was not sent, or post a window notice that
names the session.

Confidence: confirmed from source for where it is said.

Suggested bucket: `high`. It takes a drop, a refusal or an exit just after a send, followed by a switch. That is
uncommon, but the cost is work the user believes is running, possibly for hours.

Possible cover: `R-CZFGC` in the app's direct agent contract covers keeping the prompt while another session is open. It
doesn't say whether the user is told. `plans/queue/keep-typed-messages.md` (held) adds warnings inside the conversation
and beside the editor only.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
