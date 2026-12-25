# The template editor saves a relative folder that no session can start in

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user makes a template for a project and types `projects/app` as its folder, meaning the one in their home. The field's
help says only "the working folder on the selected host", and Save succeeds.

Later they use the template and the start is refused with "working directory is not absolute: projects/app (a relative
path would resolve against the supervisor process, not the client)". That does not say to write `~/projects/app`, or
that the template needs changing. Correcting the folder in the launcher helps once; the template stays wrong.

## Details

Confidence: confirmed from source that the value saves and that the host refuses it. That the host's words reach the
screen unchanged was not traced.

`Draft::refusal` (`crates/gui/farhelm-gui/src/templates/fields.rs:501-555`) refuses only an empty destination. The
shared checks, `check_template_shape` and `check_stored_template_fields` in
`crates/farhelm-proto/src/launcher.rs:601-760`, do not look at the folder. Applying a template copies it as it is. The
refusal comes from `crates/farhelm-supervisor/src/service/core.rs:4391-4399`. The launcher's own folder field does state
the rule in its help: "an absolute path or starting with ~" (`crates/gui/farhelm-gui/src/launcher/view.rs:2765`).

Fix: at Save, refuse a folder that does not start with `/` or `~`, with words such as "Start the folder path with / or
~/", and give the field the launcher's help. Whether the folder exists can still wait for the launch.

Bucket: `other`. An easy mistake that is easy to correct once understood.

Coverage: `template-editor-saves-invalid-repository.md` and the plan `template-editor-refuses-bad-values.md` add the
same kind of check for the repository and do not mention folders. The two belong in one change.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.

The template commands for agents save such a folder too. An agent uses `--cwd .`, as it would with `farhelm spawn`, the
user allows the card, and the template can never start a session. `write_template_for_agent`
(`crates/farhelm-helm/src/agent_requests.rs:3439-3625`) calls the same `check_template_shape` as the editor, before the
card, so a check there covers both routes. Resolving `.` in the command would be wrong, because the folder belongs to
whichever host launches the template.

The plan `template-editor-refuses-bad-values` is about the app's editor only.
