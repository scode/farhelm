# A template whose recipe is gone shows "Unavailable recipe" and not which one

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user deletes a recipe and later opens a template that used it. Recipe reads "Unavailable recipe" and its help is a
general sentence. In the launcher the name appears only after pressing Launch. In the template editor it never appears,
so the user cannot tell which recipe to recreate or what to put in its place.

## Details

`build_placement_controls` passes the constant "Unavailable recipe" and the general help to `Select::retained`
(`crates/gui/farhelm-gui/src/launcher/destination_rows.rs:249`), although `target.recipe()` holds the name. The launch
refusal does name it (`crates/gui/farhelm-gui/src/launcher/request.rs:922-924`). Add host already labels the same state
with the name followed by "(unavailable)" (`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:584`).

Fix: use the recipe's name, as host text, followed by "(unavailable)", with help that says to choose another recipe or
create this one again in Settings. Tests at `templates/editor_tests.rs` and `launcher/entry_tests.rs` pin the present
words.

Confidence: confirmed from source. Suggested bucket: `other`.

A recipe cannot be renamed, and one that a host still uses cannot be deleted (R-M101V), so a template is the ordinary
way to get here.

Possible cover: none found.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
