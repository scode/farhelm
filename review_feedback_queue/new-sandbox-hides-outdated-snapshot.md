# New sandbox does not say that the chosen recipe was edited after its snapshot was built

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds a package to a recipe and saves without pressing Rebuild snapshot. Later they choose that recipe in New
sandbox. It is offered like any other and nothing says that its snapshot is older than the recipe. The billed sandbox
starts without the package. The warning exists, but only on the recipe's row in Settings.

## Details

The Recipes page compares the recipe with its snapshot and warns "Base changed since this snapshot was built" and
"Packages changed since this snapshot was built" (`crates/gui/farhelm-gui/src/settings/recipes.rs:351` and `:362`). The
launcher receives the same recipe and snapshot, but `recipe_refusal`, `artifact_refusal`, `needs_snapshot` and
`recipe_listing` (`crates/gui/farhelm-gui/src/environment_ui.rs:925-1090`) look only at a missing snapshot, the base,
the size and the disk. Add host has the same gap.

Fix: a note under Recipe in New sandbox and in Add host with the same words and the existing button to the Recipes page.
It should not block Launch, since the old snapshot works.

Confidence: confirmed from source. Suggested bucket: `other`, because the warning is shown where the edit is made and a
rebuild fixes it.

Possible cover: R-1Q83D says that the recipe row warns, and "Surface the mismatch before new creation, including
shortcuts". That sentence follows the disk size warnings and its tests are about disk size, so it is unclear whether it
promises this warning. `container-recipe-ready-after-edit.md` is the same theme for container images, which have a
separate cause and fix.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
