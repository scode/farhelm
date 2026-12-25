# After adopting a reinstalled host, its launch templates stop working and nothing connects the two

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user reinstalls a server that one of their launch templates points at, chooses Adopt as Farhelm advises, and the
server connects under its old name. The template then refuses to apply, saying that its host "names an install no host
here has (it may have been replaced or removed)", while that host is in the list and connected. The template editor
shows "Previously saved host (unavailable)". New session on that host offers no recent folders or setups. Neither the
advice to adopt nor the refusal mentions templates, names the host, or says to choose the host again in the template.

## Details

Suggested bucket: `other`. The user can choose the host again in the template and type the folders again. Only
suggestions are lost.

`adopt_identity` purges the launch, folder and create history that belongs to the old installation
(`crates/farhelm-helm/src/store.rs:10282-10299`) and leaves the templates for sessions directly on that host as they
are. Such a template stores the installation's ID and matches only that. The refusal is written at
`crates/farhelm-proto/src/launcher.rs:1299-1304`, and the editor's label is in
`crates/gui/farhelm-gui/src/templates/editor/rows.rs`, about 735. The Adopt texts at
`crates/gui/farhelm-gui/src/hosts/menu.rs:372-402` and `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:713-716` list
only permissions, credentials and tunnels.

Fix: let the refusal say what to do, for example "Choose its host again in Settings, Templates", and let the text or
question of Adopt say how many templates point at the host. Moving such templates to the new installation as part of
Adopt would be simpler for the user and needs a decision against R-N5PTQ. This is related to the missing question at
Adopt, which is a separate item from the same review; the refusal's wording would remain wrong after that is fixed.

Confidence: confirmed from source.

Possible cover: R-N5PTQ makes a retargeted row's template inapplicable "rather than silently aiming at the successor",
and R-5QZ93 says a retargeted row cannot expose the old history. They explain the behavior and say nothing about telling
the user. This item is about ordinary hosts. Since pull request 6156, Adopt on a container host also takes the host out
of its container templates and forgets its recent container setups. That is decided (R-43XN2, R-505C2), but the Adopt
texts don't mention it either, so the same sentence should cover both.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
