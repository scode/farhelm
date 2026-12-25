# An older template opens as "Unsaved changes" though nothing was changed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Templates used to have a workspace-trust setting. A user who saved one with it opens the template today only to look.
The heading at once says "Unsaved changes" in the warning color, and Save is lit. No field looks different, so they
wonder what they touched.

Closing the dialog asks nothing, which contradicts the label. It happens at every opening until they save.

## Details

Confidence: confirmed from source.

`Draft::from_template` drops the old setting (`crates/gui/farhelm-gui/src/templates/fields.rs:478-488`), while the copy
the editor compares with keeps the stored fields as they came (`templates/editor.rs:270-290`). The two differ, so the
heading says "Unsaved changes" (`editor.rs:1177-1201`). The helm sends the stored fields unchanged (`launch_templates`
in `crates/farhelm-helm/src/store.rs`), so the old setting does reach the app.

A similar older template, one without a launch mode, gets a hint that explains itself (about `editor.rs:1130`). This one
gets none.

To verify: open a template that has a launch mode and a stored `workspace_trust`.

Fix: add a hint such as "This older template has a workspace trust setting that is no longer used. Saving removes it.",
or leave that field out of what the label counts.

Bucket: `other`. Confusing and harmless.

Coverage: an exception in `R-W310D` says that a removed workspace-trust field "enables Save but never makes leaving
ask". That specifies the state and does not explain the label to the user. The filter on upgrades needs a second rare
condition, and here opening the template is enough.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
