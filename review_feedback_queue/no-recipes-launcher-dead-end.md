# With no recipes yet, New sandbox and New container ask for a recipe and never say how to make one

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A new install has no recipes. A user with Podman working, or with Tensorlake set up, picks New container or New sandbox
to try it. The Recipe control reads "Choose a recipe", but clicking it or pressing a key on it does nothing at all.
Launch answers "Choose a recipe before launching". Nothing says that there are none, what a recipe is, or that one is
made in Settings on the Recipes page. This is the first step of both features and it leads nowhere.

## Details

`environment_choices` (`crates/gui/farhelm-gui/src/launcher/destination_rows.rs:98-134`) deliberately offers a place
with an empty recipe name "so the recipe control can explain what is missing". The control explains nothing: it has the
placeholder "Choose a recipe" (line 248) and general help. `Select::open` returns silently when it has no options
(`crates/gui/farhelm-gui/src/components/select.rs:624`), yet the control is drawn as usable. The same happens while the
catalog is loading or unreadable, since the control is then given an empty list.

`environment_refusal` (`crates/gui/farhelm-gui/src/launcher/request.rs:918-920`) returns `CHOOSE_RECIPE` for an empty
name, with no link, without checking whether any recipe exists. The "Open Settings" button for recipes belongs to the
snapshot build rows (`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:230-238`), which are absent with nothing
to build and always absent for containers. The Tensorlake setup line leads to the Tensorlake page, not to Recipes. The
template editor has the same dead control.

An empty catalog is an expected state: Settings says "No recipes yet"
(`crates/gui/farhelm-gui/src/settings/recipes.rs:770`) and the review found nothing that seeds one. Add host avoids the
problem with a "New recipe" option in its own list (`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:329`).

Fix: when no recipe fits, say "No recipes yet" with one sentence on what a recipe is and a button to the Recipes page,
link the refusal there as well, and give an empty select an unavailable row that explains itself.

Confidence: confirmed from source; that nothing seeds a recipe rests on a keyword search. Suggested bucket: `high`,
because every first use of either feature from the launcher meets it.

Partly covered elsewhere: the endless "Checking build status" line and a template saved without a recipe. Both are fixed
(`container-build-status-checks-forever.md` and `template-editor-saves-missing-recipe.md` in
`TRIAGE_OUTCOMES_ARCHIVE.md`). Neither gives the user a way to a first recipe. R-DHHS2, R-B0KFE and R-9BKQW do not
mention an empty catalog.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
