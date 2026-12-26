# A failed container image build is not marked as a failure

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A container recipe's first build fails on a host. Its line in Settings, Recipes then reads, for example, "build-box ·
container setup failed (exit status 100): ..." in the same color as every healthy line, with the usual Rebuild button.
If the reason is terse, nothing tells the user that a build failed, or that this is why launches fail. A Tensorlake
recipe's failed build is red, begins with "Snapshot build failed", and offers Retry.

## Details

Bucket: `other`. The reason itself is on screen, so this costs attention and understanding.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`image_line` (`crates/gui/farhelm-gui/src/settings/recipes/places.rs:310-400`) draws `place.reason` with no
introduction, always in the ordinary text color (395), and always labels the button 'Rebuild' (375). The helm puts two
different things into that one field: `reason: failure.or(freshness)`
(`crates/farhelm-helm/src/environment/build.rs:659`). The app therefore cannot tell a failed build from a note that an
image is old.

The helm adds 'Rebuild failed: ... New sessions use the previous image.' only when a usable previous image exists
(around line 610). A failed first build gets no such words.

Fix: send the failure apart from the freshness note, draw it in the failure color with 'Image build failed:' before it,
and name the button Retry when nothing usable exists.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: none that accepts it. R-1927H asks for the failed step and reason on the snapshot row.
`container-build-failure-omits-step.md` records the missing step. The old text shown during a new build is fixed (the
triage outcome `recipe-line-hides-running-preparation.md`).
