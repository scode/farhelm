# The container image field does not say how private or short image names work

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user enters their company's private image. They are signed in to the registry on their laptop, but the build fails
with the registry's refusal, because Podman on the container host does the download and has no login there. Another user
enters `myteam/dev` as they would for Docker and gets an error about short names. The form says only "The container
image's full reference".

## Details

Bucket: `other`. Experienced Podman users will know, and the fix is one command or a longer name.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

The field's help is in `crates/gui/farhelm-gui/src/settings/recipes/editor.rs:1116`. `pull_base`
(`crates/farhelm-helm/src/environment/podman/build.rs:1112-1127`) passes the text on as it is and returns Podman's
error.

Fix: extend the help: 'Include the registry, for example docker.io/library/debian:13. Podman on the container host
downloads it; for a private image, run podman login there first.' Repeat the hint that fits when a pull fails.

Confidence: likely. The help and the route are confirmed from source, also on the main branch checked while recording.
Podman's exact words and its short-name settings, which differ by distribution, were not run.

Possible cover: none found.
