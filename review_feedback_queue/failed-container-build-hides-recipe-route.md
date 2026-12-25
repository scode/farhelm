# After a container's image build fails because of its recipe, the launcher offers no way to the recipe

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A container recipe is first tried out by launching from it. If a package name is wrong, the launcher returns minutes
later with "Not launched. container setup failed" and the build output. The only button is Launch, which repeats the
wait and the failure. The user has to know that recipes are edited in Settings on the Recipes page. New sandbox has a
button that opens that page and keeps the draft.

## Details

`recipe_builds` (`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:231`) returns early for containers because
`build_notice` is `None` for them (`crates/gui/farhelm-gui/src/environment_ui.rs:1059`), and it is the only place in the
launcher that draws a button to the Recipes page. A failed run comes back through `run_failed`
(`crates/gui/farhelm-gui/src/launcher/launch.rs:1113`), and `RefusedLaunch` (line 1250) has no field for a link.

The message is built in `crates/farhelm-helm/src/environment/podman.rs:596` and given its "Not launched." lead in
`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1344`.

Fix: beside a failed environment launch whose preparation failed, offer a button that opens the chosen recipe in
Settings and keeps the draft.

Confidence: confirmed that no link is drawn. That a bad package arrives in exactly these words was read from the script
runner and not traced through every build step. Suggested bucket: `other`.

Possible cover: R-9BKQW lists the messages with a Settings button. This one is not among them, and it names no setting
in words either.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
