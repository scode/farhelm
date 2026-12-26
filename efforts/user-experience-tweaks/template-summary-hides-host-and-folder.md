# Template lists say "Host" and "Destination" without saying which

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with one template per project opens the template list, where Enter starts a session at once. Three rows read
"Agent launch · Codex · Host · Destination". Nothing shows which machine or project each one uses, so apart from the
name the rows are the same. The user has to open the template editor, or launch one and look.

## Details

`crates/gui/farhelm-gui/src/templates/summary.rs` adds the bare words Command (`:123`), Host (`:153`) and Destination
(`:156`), while the model, session name and wrapper show their values. `summary_tests.rs` pins the bare words. The same
line is used in the Templates window, the quick switcher, the Cmd+J list and New's search. The module docs say values
are shown because they are what tells two templates apart, and explain leaving out commands because they are long. They
give no reason for the host or the folder.

Fix: show the folder, or the GitHub repository, and the host's name when Farhelm still knows that host, placed early
enough to survive truncation. A template stores its host by installation identity, so the name has to be looked up in
the current host list. `container-template-summary-shows-host-number.md` needs the same lookup.

Confidence: confirmed from source, not run. Suggested bucket: other; the template's name often helps and the editor has
the values. Possible cover: none found.

Source: the whole-product user-experience review of the commit above; source analysis only.
