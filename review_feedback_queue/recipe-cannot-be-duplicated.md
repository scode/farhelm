# A recipe cannot be duplicated, so a new name or a variant means retyping everything

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user saves a recipe under a mistyped name, or wants a second recipe with one more package. The name cannot be
edited, and nothing copies a recipe. They must open New recipe and retype every field, and the two forms cannot be open
together, so they keep going back to look up values.

## Details

`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:327-330` makes a saved name read-only. The list row offers only
Edit (`crates/gui/farhelm-gui/src/settings/recipes.rs:654-680`), and the editor's footer offers Delete, Cancel and Save
(`editor.rs:736-812`). `Draft::from_view` (`crates/gui/farhelm-gui/src/settings/recipes/draft.rs:99-143`) already turns
a saved recipe into a full draft.

A fix adds Duplicate, which opens a new recipe with that draft and an empty name. It needs no helm change.

Confidence: confirmed from source.

Suggested bucket: `other`. It is an inconvenience with a manual way round.

Possible cover: R-M101V says that names are permanent and that renaming means creating a new recipe. It does not mention
or accept the lack of a way to copy one.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
