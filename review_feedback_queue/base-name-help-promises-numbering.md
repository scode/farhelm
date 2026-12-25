# The help for a template's base name promises numbering that ordinary folders never get

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user makes a template for their project folder with the session name `app-review`, left as a base name. The help says
it "uses this name as-is, or adds -2, -3, … if it's taken". They start three sessions and get three rows called
`app-review`.

The numbering happens only for managed checkouts, and the help does not say so. What it says about a fixed name, that it
reports a conflict, misleads in the same way.

## Details

Confidence: confirmed from source and from the rule. That a fixed name reports no conflict in an ordinary folder follows
from the documentation, which says the name is always used as written there.

The text is `NAME_KIND_HELP` (`crates/gui/farhelm-gui/src/templates.rs:100-101`). It is shown whatever the destination
is, in the editor (about `templates/editor/rows.rs:848`) and in Save as template (`templates/save_panel.rs:383`).
`numbered_base` (about `launcher/draft.rs:1397`) gives nothing without a chosen checkout repository.

Fix: say when it applies, for example "In a managed checkout, adds -2, -3, … if the name is taken. In an ordinary folder
the name is used as written."

Bucket: `other`. Wrong information with a mild effect.

Coverage: `R-YT3JS` says "Ordinary folder destinations use a base name as-is, without numbering." It settles the
behavior, which this item does not dispute. `R-2FT2A` says "The help explains numbering and conflicts", which the help
does incorrectly here.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
