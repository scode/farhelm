# A template's resume command is silently ignored when no agent type is set

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user makes a command template with a command and a resume command. They do not think of Agent type, which is another
item in the add menu. Save accepts the template and shows nothing unusual.

The resume command is never used. The launcher hides its Resume controls when no agent type is chosen, so applying the
template gives no sign either. Later the session ends and Restart is unavailable.

## Details

Confidence: confirmed from source.

`Field::offered` (`crates/gui/farhelm-gui/src/templates/fields.rs:200-229`) offers Resume to every command template, and
no hint or refusal mentions the agent type. The launch sends the resume command only when an agent type is declared
(about `crates/gui/farhelm-gui/src/launcher/request.rs:602`), and the launcher draws the Resume controls only then
(`launcher/view.rs:2574`). The documentation page on custom commands states the requirement.

Fix: a hint on the row, such as "Used only when the command has an agent type." A refusal would be too strong, because
another template applied together with this one may supply the agent.

Bucket: `other`.

Coverage: none found. `blank-resume-command-disables-restart.md` is about the same row and a different mistake; the two
hints should be written together.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
