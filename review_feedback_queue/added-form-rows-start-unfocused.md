# Add tunnel and New recipe do not put typing in their first field

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Press Add tunnel and type a port. Nothing appears, because the new row's first box does not have focus, and a keyboard
user has to tab backwards to reach it, for every row. Press New recipe in Settings and type its name. Nothing appears
either: focus is on Back, so Enter would leave the form. New credential, on a neighboring page, starts in its name
field.

## Details

Both Add tunnel handlers only append a row (`crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs:440-447` and
`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:689-704`), and `TunnelRow::new` moves no focus
(`crates/gui/farhelm-gui/src/components/tunnel.rs:91-120`). The recipe editor's `start` returns Back in Settings for a
new recipe as for a saved one, and Name in Add host (`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:385-395`).
The credential editor returns Name for a new credential
(`crates/gui/farhelm-gui/src/settings/credentials/editor.rs:134-142`).

A fix focuses the new row's first field after Add tunnel, and Name for a new recipe. The comment on `start` explains
that focus on Back brings the top of the editor into view, so scrolling to the top has to be kept.
`focus::focus_in_layer` already handles a control that is not drawn yet.

Confidence: confirmed from source.

Suggested bucket: `other`. One extra click per form or row.

Possible cover: `R-VZESP` says that the recipe editor opens at its top "with Back beside its title". It does not say
that focus belongs on Back.

This came from the whole-product user-experience review. It was read in source, not run.

`crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs:226` pins the present start on Back. For a saved recipe,
whose name cannot change, starting on Back is reasonable and can stay.
