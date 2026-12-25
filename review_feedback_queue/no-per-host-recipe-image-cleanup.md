# A container host cannot be removed without deleting its recipes everywhere

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user no longer wants to use a working machine for containers and removes it from Hosts. Farhelm refuses: "This host
still has recipe images or helpers for rust. Clean them up on this host first." There is no button that does this. The
only action that removes the images is to delete the whole recipe, and that is refused while any container on any
machine uses it. To retire one machine, the user has to delete containers on another, with the work in them, and then
write the recipe again.

## Details

Bucket: `high`. It is a dead end on an ordinary task, with a harmful way around. It touches `highest` because following
the path to its end deletes other containers and their files. Each of those deletions has its own warning, so it was not
put there.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

The refusal is `referenced_place_reason` (`crates/farhelm-helm/src/store/podman.rs:350-388`). The only caller that
cleans a host's images fully is recipe Delete, through `clean_images`
(`crates/farhelm-helm/src/environment/podman/build.rs:1053`), which covers all hosts at once. `hosts_using_recipe`
(`environment/recipes.rs:719`) refuses it while any host uses the recipe. Settings, Recipes offers only Rebuild on each
host line.

Fix: add 'Remove images' to a recipe's line for one host, or let removing the host remove Farhelm's own images there
after a confirmation. Images still in use by a container on that host must be refused by naming the container.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: `gone-container-host-cannot-be-removed.md` covers a machine that no longer answers. The planned
`containers-leave-nothing-behind` shortens this refusal and adds 'Forget this host' for such machines only. Its offer is
not made when the recorded machine answers, so a working host stays stuck.

One ordinary launch leaves a host in this state (`needs_cleanup`,
`crates/farhelm-helm/src/environment/recipes.rs:94-102`), also after all of its containers have been deleted. Changing
the host's address is refused for the same reason. The only button beside the image is Rebuild
(`crates/gui/farhelm-gui/src/settings/recipes/places.rs:373-380`). At the least, the refusal should say that deleting
the recipe is what frees the host. R-S6JK2 requires the refusal to name what is in the way and does not accept the
missing cleanup.
