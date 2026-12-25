# New opened beside a sandbox session refuses every template that sets a folder

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user looking at a sandbox session opens New and applies their project template, which sets a folder. Nothing is
applied, and the message says that "its folder a new environment starts in its home directory". The user chose no
sandbox: New had preselected one because a sandbox session was open. The same template works in New beside an ordinary
session, and its shortcut works with New closed. The result depends on which session happened to be open.

## Details

`new_beside_open_session` (`crates/gui/farhelm-gui/src/launcher/entry.rs:116-127`) seeds New's placement from the open
session's sandbox or container. `new_prefill` (`:179`), which quick launches use, does not. The shared check
(`crates/farhelm-proto/src/launcher.rs:1348-1357`) refuses any folder other than the home folder once a new environment
is chosen.

Fix: treat a preselected environment as a default that a template's folder may replace, falling back to Existing host.
Or keep the refusal and say that New is set to a new sandbox, and to choose Existing host under Runs on first. Verify
with a sandbox session selected and a template that holds only a folder.

Confidence: confirmed from source, not run. Suggested bucket: other; the user can change Runs on once they understand
the cause. Possible cover: R-WF938 specifies the preselection and R-43XN2 that a recipe with another folder does not
apply. Neither mentions an environment the user did not choose. The broken sentence itself is
`template-refusals-garbled-and-unnamed.md`.

Source: the whole-product user-experience review of the commit above; source analysis only.
