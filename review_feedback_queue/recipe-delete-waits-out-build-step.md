# Deleting a recipe during a container build waits for the current step

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user deletes a recipe while its image is being built. The question says "Any running builds will be cancelled". The
build goes on installing packages. After 20 seconds the app says that the deletion carries on, and the recipe stays in
the list. Pressing Delete again answers only "recipe rust is already being deleted". Nothing says that a build step is
being waited for.

## Details

Bucket: `other`. The recipe does go in the end.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`check(cancel)` (`crates/farhelm-helm/src/environment/podman/build.rs:632`) runs only between steps, and one step may
take 1,800 seconds. `cancel_podman` (`crates/farhelm-helm/src/environment/build.rs:830`) sets the signal and waits for
the job. The second answer is at `crates/farhelm-helm/src/environment/recipes.rs:1412`. The question is in
`crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:239`.

Fix: stop the running step by removing the build's helper container when the signal is set. Failing that, show 'Waiting
for the build to stop' on the recipe.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-EGJ9Q says that a build is cancelled between commands. It gives no reason and does not accept the
wait.
