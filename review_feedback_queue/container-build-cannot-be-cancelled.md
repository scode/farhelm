# A container image build cannot be cancelled

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts a container session and sees at once that the recipe has the wrong package list. The build downloads and
installs for many minutes. There is no Cancel in the launcher, in Hosts or in Settings. Closing the launcher leaves the
build running, and a new attempt with the recipe waits for it.

## Details

Bucket: `other`. It wastes time and machine capacity, and the build ends by itself.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

A cancel signal exists, but only recipe Delete sets it (`cancel_podman`,
`crates/farhelm-helm/src/environment/build.rs:830-850`), and that is refused while the launch's own host entry uses the
recipe. No cancel control exists in the launcher or in Hosts. Each installing step may take up to 1,800 seconds
(`IMAGE_WORK`, `crates/farhelm-helm/src/environment/podman.rs:33`).

Fix: offer Cancel beside the build's progress. It should stop the running step, not only the next one; see
`recipe-delete-waits-out-build-step.md`. When several launches wait for one build, cancelling should say so.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-0QNVS and R-EDWSR say that closing the app does not stop the work. They do not discuss a wish to stop
it.
