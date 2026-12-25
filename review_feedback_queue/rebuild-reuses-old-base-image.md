# Rebuild never fetches a newer version of a container recipe's base image

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A team publishes a new version of its development image under the same tag. The user presses Rebuild on the recipe,
waits minutes, and sees it finish. New sessions still run on the old image, because Farhelm downloads the base only if
the host has no copy. Nothing says so. The way out is to log in to the host and pull or remove the image with Podman,
which the user would have to guess.

## Details

Bucket: `high`. Rebuild is the control for getting something newer, and it silently does not do so for the part the user
chose. It affects everyone whose base has a moving tag.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`pull_base` (`crates/farhelm-helm/src/environment/podman/build.rs:1112-1127`) runs `podman image exists` and pulls only
when it fails. `software` (205-348) uses it in the same way for a first build and for a rebuild. Farhelm never removes
the user's base image, so the first copy stays for good.

The button's help says 'Rebuild this recipe on this host. Existing containers keep their files.'
(`crates/gui/farhelm-gui/src/environment_ui.rs:643`). It does not mention the base.

Fix: on an explicit Rebuild, pull the base again when its reference is not pinned to a digest, and go on with the local
copy, saying so, if the registry cannot be reached. An image that exists only on the host must keep working. At the
least, the help should say that the base is not downloaded again.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-YQE0R says 'Farhelm may pull a recipe's image when it is missing'. That describes a pull and does not
say that Rebuild reuses an old one or why.
