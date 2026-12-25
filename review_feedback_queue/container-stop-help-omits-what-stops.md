# The top bar's Stop help for a container session does not say what Stop does

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with a session in its own container wonders what Stop will do and rests the pointer on it. The help says "The
container keeps running until you suspend or delete it. Suspending freezes its processes; its memory stays in use on its
host." It says nothing about the agent, so a reader can take it to mean that Stop leaves things running. One click ends
the agent and closes its terminal tabs. For any other session the help says "Stop the agent and close its terminal
tabs".

## Details

Bucket: `other`. The help misleads on a button that acts at once when no terminal tabs are open.

`action_button` (`crates/gui/farhelm-gui/src/session_pane/header.rs:1054`) replaces the ordinary sentence (`hover_help`,
`header.rs:266`) with `stop_help` (`crates/gui/farhelm-gui/src/environment_ui.rs:1234`). That text is documented as
"What plain Stop leaves running". Elsewhere it only follows the consequence: the Stop question puts it after "Stop the
agent and close 2 terminal tabs?", and the row menu shows it beside help that names what ends
(`crates/gui/farhelm-gui/src/session_list/menu.rs:1182`).

Fix: lead with "Stop the agent and close its terminal tabs." and let the container sentence follow. Use the word shell
for a shell session, as `hover_help` does.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
