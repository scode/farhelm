# Replace with on an ended session does not say that its conversation will be lost

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host rebooted and a session reads as interrupted. Restart would bring its conversation back. The user would like a
different model, so they choose Replace with, change the setting and press Replace. The new agent knows nothing of the
earlier work, and the old session with its resumable conversation is deleted. The form does say "Start a new session,
then delete the current one", but it never mentions the conversation. Plain Replace, one menu item away, asks first and
says that replacing discards the conversation. Replace with says it too while the old agent is still running. The
warning is missing only when the conversation is all that is left to lose.

## Details

`launcher_warning` (`crates/gui/farhelm-gui/src/session_list/replace.rs:139-152`) returns no text and the guard
`NothingAlive` when `delete::shows_nothing_alive` holds, that is, for an ended or interrupted agent with no open tab.
`source_warning_line` in `launcher/view.rs:1487-1506` then draws nothing. `replaced_program` in the same file as the
first (about 74-120) already has wording for exited and interrupted sessions that names the conversation, which plain
Replace uses. What remains on the form is the guidance line (`launcher/view/search.rs:837`) and the button's hover help
(`launcher/view.rs`, about 3306: "Start this session, then delete the old one and its state"). The first Enter in the
fresh form launches.

`launcher/replace_with_tests.rs::replace_with_warns_about_a_running_source_and_sends_its_guard` and
`replace_with_follows_the_source_and_sends_the_guard_it_shows` pin the missing warning, so a fix changes them.

A fix keeps the `NothingAlive` guard and shows the conversation sentence whenever the source has a conversation that
Restart could resume.

Confidence: confirmed from source. Whether the agent's own history still holds the conversation, so that a user could
reopen it outside Farhelm, was not checked. Suggested bucket: `highest`, uncertain. The route is ordinary, and a
conversation that Restart could resume is dropped. The open point is whether "delete the current one" tells the user
that. The launch button is what confirms the deletion, and a confirmation limits what the user agreed to. Plain Replace
in the same app does name the conversation. If triage finds that the form's words are enough, this is `high`.

R-2PHC8 says that the launcher shows Replace's warning "while the source's main program or any tab is alive". It gives
no reason for leaving the conversation unmentioned otherwise, so it may be meant to cover this but does not accept it.
This came from the whole-product user-experience review.
