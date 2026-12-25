# A running snapshot build cannot be stopped and does not show how long it has run

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Build snapshot and then notices a wrong package. The row says only 'Building snapshot: installing
packages (step 5 of 9)'. There is no button to stop it. They can fix the recipe, but the old build goes on billing to
its end, and then they pay for a second one. The only control that ends it is Delete, which throws the recipe away. If a
step hangs, the row looks the same for up to 45 minutes.

## Details

The Building arm of `snapshot_status` (`crates/gui/farhelm-gui/src/settings/recipes.rs:373-384`) returns no action and
drops `started_at`, which the helm sends (`crates/farhelm-proto/src/recipes.rs:526`). The preparation line on the same
row does show elapsed time (`crates/gui/farhelm-gui/src/settings/recipes/prepared.rs:78-93`). The helm's recipe routes
are create, update, delete and build (`crates/farhelm-helm/src/lib.rs:906-930`). `ActiveBuild` has a cancel channel, but
only recipe deletion sends on it (`crates/farhelm-helm/src/tensorlake/build.rs:251-255`, `:1363`). The step limits are
at `crates/farhelm-helm/src/tensorlake/build.rs:176-191`: 45 minutes for packages and 30 for the snapshot.

To verify, read those places and search for another sender of the cancel. A fix adds a Cancel build control that uses
the existing cooperative cancel, sweeps the build sandbox as a failed build does, and keeps the previous snapshot. The
elapsed time needs only the field that is already sent. Container image builds have the same two gaps.

Confidence: confirmed from source.

Suggested bucket: `other`. The wasted time and money are bounded, because every step has a limit.

Possible cover: R-1927H and R-VBYPY describe the row's step and actions, R-G6YCY cancels a build only as part of
deletion, and R-A4JWA describes how cancelling works. None says that the missing control is accepted.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.

The launcher shows the same build in its own row (`build_row`,
`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:340`) and has the same gap, so the action is needed there as
well as in Settings. A user who picked the wrong recipe in the launcher and accepted the billed build meets it there.

The only place that mentions ending a build is the question asked before deleting the recipe
(`crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:239`). R-B0KFE says that accepted work finishes when the
launcher closes. It does not accept that the user has no way to stop it.
