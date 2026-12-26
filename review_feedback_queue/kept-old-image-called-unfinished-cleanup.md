# An old image kept for a running container is reported as unfinished cleanup

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user rebuilds a recipe while older containers made from it are still in use. The recipe's line now says "Cleanup
from an earlier build is unfinished". Farhelm is right to keep that image, but the words sound like a fault. After the
user deletes the old container the words still stay, until the recipe is built again, and the image goes on using disk
space.

## Details

Bucket: `other`. Harmless words that cause doubt, and some disk space that is freed late.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`retire_images_unlocked` (`crates/farhelm-helm/src/environment/podman/build.rs:954-1041`) skips an image that is in use.
`place_view` (`crates/farhelm-helm/src/environment/build.rs:590`) reports unfinished cleanup whenever any old image is
still recorded. Cleaning is tried only during a build and a recipe Delete, never when a container is deleted.

Fix: tell the two cases apart. For an image in use, say 'The previous image is kept while a container uses it' or
nothing. Try the cleanup again after a container of that recipe is deleted.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-APDPJ says that old images are removed once nothing uses them. It does not accept either the words or
the delay.
