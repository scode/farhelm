# Settings search opens the top of the page instead of the setting that was chosen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Type "grace" in Settings search and press Enter on Grace period. Notifications opens at Sounds, with the search cleared
and nothing marked. The setting is far below, inside the ntfy card. Quiet hours and Topic, on the same page, do jump to
their controls, so this looks broken. GitHub tokens and API endpoint tokens open Credentials at its top in the same way.

If a credential is being edited, choosing any Credentials result, the Tensorlake API key included, shows that editor and
not the result.

## Details

The catalog gives these entries `Target::Top`: Grace period (`crates/gui/farhelm-gui/src/settings/search.rs:551-559`),
Priority (`577-587`), Quiet hours priority (`620-627`), the credential lists (`375-378`), Tensorlake's SSH key and
leftover sandboxes (`336-342`) and the leftover containers (`358-363`). `open_search_target` finds no control for them,
scrolls the page to its start and puts focus back in the search field
(`crates/gui/farhelm-gui/src/settings.rs:1334-1348`).

With a credential editor open, `key_focus` returns nothing
(`crates/gui/farhelm-gui/src/settings/credentials.rs:388-392`), and the overview, which offers "Resume editing
credential", is revealed only after a failed key save.

A fix gives these entries a target that scrolls to the group. The credential lists already keep focus handles for their
Add buttons (`crates/gui/farhelm-gui/src/settings/credentials.rs:332`), and the SSH key already has a target that
messages use, `Target::TensorlakeSshKey` (`crates/gui/farhelm-gui/src/settings.rs:1297`). A chosen Credentials result
should reveal the overview.

Confidence: confirmed from source.

Suggested bucket: `other`. The right page opens and the setting can be found by scrolling.

Possible cover: the summary of `R-2KR14` sends "a choice group" and "a help entry" to the top of the section. It only
specifies this: its detail explains the top for controls that are unavailable and gives no reason for groups, so a fix
changes that rule.

This came from the whole-product user-experience review. It was read in source, not run.
