# The YOLO question's permanent answer never says where to turn the question back on

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a host that asks before YOLO launches, one answer is "Start, and don't ask again on this host". After that click
every YOLO launch on the host starts without a question. Neither the answer nor anything afterwards says that this is a
setting or where it is. A user who wants the question back has to find the switch "Start YOLO sessions without asking"
in that host's own settings, not in the app's Settings, where the other "don't ask again" answers are undone.

## Details

The answer is built at `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:644-650` with the help "Start this
session and stop asking before YOLO launches on this host". The switch it turns on is in
`crates/gui/farhelm-gui/src/hosts/settings.rs:595`.

The comparable answers do say how to undo them. Host setup and host removal carry the footer "Change "don't ask again"
anytime in Settings" (`crates/gui/farhelm-gui/src/hosts/setup.rs:115`), and the agent setup question says so in its help
(`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:303`). An inline question has no footer
(`crates/gui/farhelm-gui/src/prompt.rs:545-548`), so the words need a line of their own or the answer's help.

A fix adds a sentence such as "You can change this in the host's settings." to the question.

Possible cover: R-W3WBW and R-V6G9Y specify what the answer writes and the order of the answers, not telling the user
how to undo it. The plan `settings-links-at-control` adds links to other messages and not to this question.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
