# One look at a blocked agent's session removes its waiting mark

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent can tell Farhelm that it is blocked and needs the user. Its row turns red and reads Waiting, exactly like a
session with a question on screen. Clicking the row to see what it wants removes the mark at once. If the user looks
through several red sessions first, or is interrupted, the blocked ones now look like finished, already read work and
drop out of the Waiting filter. Nothing in the list says that they are still stuck, while a session with a detected
question stays red until it is answered.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `other`. The harm is a forgotten task. It needs an agent that reports itself blocked, which Farhelm
asks agents to do only when the user turned that on (some agents or users may run the command anyway).

Route: a click or key press on a row, or a quick switcher pick, goes through `switch_to`
(`crates/gui/farhelm-gui/src/session_list/selection.rs:364`), which sends the `switch` attention signal when the row
reads waiting. The helm clears the mark for that signal without asking whether anything was answered
(`crates/farhelm-helm/src/attention.rs:71-76`, `try_clear_blocked` at 299). The row then falls back to the supervisor's
status (`session_list/status.rs:310`). For an agent that ended its turn after reporting, that is Idle, and opening the
session also marked it seen, so the dot is grey.

The app shows no banner and no reason for a blocked session (R-B8AVG, R-8QPR7), so the agent's own terminal is the only
place left that says so. Mark unread gives only the ordinary new-output mark. Settings does state the rule: "its session
shows as waiting until you switch to it or type into it" (`crates/gui/farhelm-gui/src/settings/ntfy.rs`,
`BLOCKED_INTRO`). Nothing says it where the mark disappears.

Verify by reading the switch arm and the test `a_switch_clears_the_mark_and_an_interaction_does_not` in
`crates/farhelm-helm/src/attention.rs`, which pins the behavior.

Fix: let a switch withdraw a pending phone alert but keep the mark, and clear it when the user types to the agent, when
the agent starts working again, or when the session ends. An explicit way to dismiss the mark may then be needed for an
agent that was helped some other way. The rule and the settings text change with it.

Confidence: confirmed from source. Possible cover: R-KAMR0 (`CONTRACT/session-status-row.md`) specifies the clearing.
Its accepted gap is a switch made before the row has the update, and its reason explains which terminal events do not
count, so it does not accept this. R-ECBZT keeps detected questions separate. Related: typing in a shell tab clears the
same mark, and a click can open a shell tab instead of the agent.
