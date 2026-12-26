# One setting is called Approvals, Permissions and YOLO mode in different places

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A launch from a template stops with "Choose whether this command runs in YOLO mode before launching". The user opens the
template to answer that and finds nothing by that name to add. The field is called Approvals.

On the launcher's Agent tab the same setting is called Permissions. The user has to guess that three names mean one
thing. For a command the choices differ too: the template offers "Keeps safety checks" and "YOLO", where the launcher
asks for "Yes (YOLO)" or "No".

## Details

Confidence: confirmed from source.

`Field::label` (`crates/gui/farhelm-gui/src/templates/fields.rs:85`) gives "Approvals" for both the agent's permission
mode and the command's YOLO answer. The launcher says "Permissions" (`launcher/view/choices.rs:340` and `660`,
`launcher/search.rs:298`) and "Runs in YOLO mode" (`launcher/view.rs:2411`). Refusals use the launcher's words.

Fix: use the launcher's labels in the editor and in Save as template, or one name everywhere. The documentation page on
launch templates says "approvals" and would follow.

Bucket: `other`.

Coverage: a comment at `fields.rs:43` says the shared label is deliberate because "the two are one idea for the user".
That explains sharing one word inside templates and does not explain choosing a word the launcher does not use.
`R-2AMC4` in `CONTRACT/templates.md` itself says "permissions".

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
