# The template editor points to an Agent tab that it does not have

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has a template that uses Bash, Zsh or Antigravity (Farhelm) and switches it to Command. The agent row, and the
message after Save, say to choose that agent "on the Agent tab".

The Templates dialog has no tabs. The control that fixes it is labelled "Switches launcher to", with Agent, Command and
Don't switch. The user is looking for something that is not on the screen.

## Details

Confidence: confirmed from source.

`command_agent_refusal` (`crates/farhelm-proto/src/launcher.rs:863-874`) has one wording for the launcher, which has an
Agent tab, and the template editor, which does not. The editor shows it unchanged through `Field::refusal`
(`crates/gui/farhelm-gui/src/templates/fields.rs:241-246`) and `check_template_shape`. The control is `switch` in
`templates/editor/rows.rs`. `templates/editor_tests.rs:588-594` pins the current wording in the editor.

Fix: give the editor its own sentence, such as "Set Switches launcher to back to Agent, or choose another agent type."

Bucket: `other`. A wording problem.

Coverage: none found. The function's comment wants one wording for every surface and does not consider that the editor
has no such tab.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
