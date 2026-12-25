# Model suggestions can be missing from the template editor without a reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds Model to a template. The help says "Type any model ID, or pick from the suggestions below", but there are
none below.

One cause is that Farhelm could not load the list. Nothing says so and nothing offers to try again; closing and
reopening the Templates dialog is what does it. The other is that the template has no agent type yet, and nothing says
that choosing one would bring the suggestions. A user who does not know model IDs by heart is stuck.

## Details

Confidence: confirmed from source.

`read_catalog` (`crates/gui/farhelm-gui/src/templates/dialog.rs:857-871`) marks the list as requested before reading it
and returns silently on an error, so it runs once for each opening of the dialog. `model_suggestions` in
`templates/editor/rows.rs` returns nothing without an agent or a catalog, and `model` (`rows.rs:592-600`) draws one
general hint in every case.

Fix: say "Couldn't load model suggestions" with a way to retry, and "Choose an agent type to see its models" when none
is set.

Bucket: `other`. Any model ID can still be typed.

Coverage: `R-0GZCQ` requires every failed operation to surface an error, and its listed exceptions do not include this
read. No rule was found that accepts the silence.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
