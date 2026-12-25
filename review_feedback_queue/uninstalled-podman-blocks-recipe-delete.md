# After Podman is removed from a host, its recipes and the host cannot be deleted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user stops using containers on a machine and uninstalls Podman there. Later they delete the recipe in Farhelm and
read "could not find Podman on this host". Removing the machine from Hosts is refused because it "still has recipe
images or helpers" for that recipe. The only way out is to install Podman again, and no message says so.

## Details

Bucket: `other`. It is an uncommon order of steps, and reinstalling Podman resolves it.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

Recipe Delete goes through `recipe_place_identity` and `place` to the Podman check
(`crates/farhelm-helm/src/environment/podman/build.rs:1043-1053`,
`crates/farhelm-helm/src/environment/podman.rs:242-262`, `crates/farhelm-helm/src/environment/podman_probe.rs:1163`).
The host's removal is refused in `crates/farhelm-helm/src/store/podman.rs:350-388`.

Fix: on this failure, say that Podman must be installed again to clean up, and offer to forget the images after a clear
question that they may remain on the machine's disk.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: the planned `containers-leave-nothing-behind` adds 'Forget this host', and does not offer it while the
recorded machine answers, so this case stays. `one-check-blocks-existing-containers.md` records the check that is passed
through here, and `no-per-host-recipe-image-cleanup.md` a healthy host that cannot be removed.
