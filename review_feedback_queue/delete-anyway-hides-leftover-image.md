# "Delete anyway" does not say which host may keep an image

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When Farhelm cannot confirm that an image finished saving, deleting the recipe asks "Delete recipe rust anyway? ... an
extra image may be left behind on a container host and need manual cleanup." The user cannot check first, and cannot
clean up afterwards, because the question names neither the machine nor the image, and Farhelm forgets both once they
agree.

## Details

Bucket: `other`. It is rare, and costs disk space.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

The question is in `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:224-231`. The helm sends one fixed
sentence (`capture_confirmation_response`, `crates/farhelm-helm/src/environment/recipes.rs:1395`), although it has
recorded the image's tag for each host (`absent_capture`, set in `retire_images_unlocked`,
`crates/farhelm-helm/src/environment/podman/build.rs`).

Fix: send the host's name and the image's tag, show both in the question, and offer to copy `podman image rm` with the
tag.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-FXS85 requires the consent and does not say that the missing facts are accepted.
