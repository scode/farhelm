# A mistyped container user fails the build with "no error output"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user writes a container recipe on their own image, enters the login user as `ubuntu`, and the image has only `root` or
`dev`. The image downloads, which can take minutes, and then the build fails with "container setup failed (exit status
2): no error output". Nothing mentions the user name, so they look for the fault in Podman, the image or the host. This
is an easy mistake, because many images have no ordinary user at all.

## Details

Bucket: `high`. Moderate harm, but common for anyone who brings an image: a wrong field in the form gives a dead-end
error.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`login` (`crates/farhelm-helm/src/environment/podman/build.rs:138-173`) runs `getent passwd -- <user>` in the container.
For an unknown name getent exits with status 2 and prints nothing. `script_with_proxy`
(`crates/farhelm-helm/src/environment/podman.rs:548-604`) turns every nonzero exit into an error and, with empty output,
says 'no error output'. So the better message already written in `login`, 'the image did not resolve exactly one login
account' (line 159), is never reached for the commonest case.

The recipe editor's note (`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:127-130`) lists what an image must
provide and says 'The build checks these first and fails if any are missing'. It does not say that the login user must
already exist in the image. `login` runs before the readiness script that makes those checks.

Fix: treat getent's 'not found' as its own answer and say 'The image has no user named `ubuntu`. Change Container user
in the recipe.' Add to the note that the account must already exist in the image.

Confidence: likely. The path from a nonzero exit without output to the message is confirmed from source. That getent
exits with 2 and stays silent is its documented behavior and was not run. Unchanged on the main branch checked while
recording.

Possible cover: none found. R-0GZCQ and R-QZZZ4 describe the login account without accepting this message.
