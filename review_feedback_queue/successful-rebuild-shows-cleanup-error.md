# A rebuild that succeeded shows an image cleanup error instead of "ready"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user rebuilds a container recipe. The new image works and new sessions use it. Removing the old image failed, so the
line in Settings and the note in the launcher now read "superseded image cleanup did not finish: ..." and no longer say
that the image is ready. It looks as if the rebuild failed. It stays until the next build.

## Details

Bucket: `other`. Misleading, with no effect on sessions.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

After it publishes the new pair, `prepare_images_owned` stores the cleanup error as `last_failure`
(`crates/farhelm-helm/src/environment/podman/build.rs:571-587`). Both places in the app prefer that reason to 'ready'
(`crates/gui/farhelm-gui/src/settings/recipes/places.rs:331`, `launcher/view/placement.rs`). `cleanup_pending` is set as
well and already adds the right words, 'Cleanup from an earlier build is unfinished'.

Fix: do not store a cleanup error as a build failure. Keep it as detail for the cleanup note.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: none. `failed-container-build-looks-normal.md` concerns the same field's appearance; this is a failure
that should not be there.
