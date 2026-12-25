# After confirming a recipe Delete, nothing says that it is running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user deletes a recipe that has snapshots or images on a remote machine and confirms. The question closes and the
whole form turns grey, Back included. Nothing says 'Deleting'. For up to 20 seconds they cannot tell whether the
deletion started or the form froze.

## Details

The Delete button in the footer has a fixed label with `.busy(this.deleting)`, while Save changes to 'Saving...' for its
own work (`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:736-812`). The outcome area shows only an error or a
refused Save. The helm waits up to its 20-second bound for the cleanup
(`crates/farhelm-helm/src/environment/recipes.rs`, `delete_recipe`).

To verify, read the footer. A fix labels the busy button 'Deleting…' and adds a status line that names the recipe and
what is being removed.

Confidence: confirmed from source.

Suggested bucket: `other`. The wait is bounded and nothing is lost.

Possible cover: R-KF51V covers what is said after 20 seconds, not the wait before it.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
