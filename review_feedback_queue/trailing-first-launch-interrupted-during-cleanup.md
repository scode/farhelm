# A first launch interrupted during cleanup reports a failed replacement and says the previous image will be used

Reviewed commit: a629153ab1414d80450b9e2d120e5b0109884c11

## TLDR

If Farhelm stops after preparing a new image on first launch, Settings and New session can claim a rebuild was
interrupted and new sessions use the previous image. There was no previous image.

## Details

Review environment-4/l3 at a629153ab1414d80450b9e2d120e5b0109884c11

Confirmed by source. In crates/farhelm-helm/src/environment/podman/build.rs:810-815 the preparer reserves a start. At
562-581 ordinary lazy preparation publishes the fresh image but only Rebuild clears that start there. The ordinary path
awaits helper removal at 584-587. A stop between those writes leaves a fresh pair plus a start, with no failure or
running job on reopening. crates/farhelm-helm/src/environment/build.rs:795-814 calls that an interrupted Rebuild even
for first use, contrary to R-Y8CT1's distinction. Compare these persisted writes with the trace test which exercises
explicit Rebuild only. Track publication separately from pending cleanup or use neutral wording for ambiguous states
while keeping the helper ID for cleanup. Synthesis extension confirming the ordinary caller and both consumers.
crates/farhelm-helm/src/provisioning/tensorlake_add.rs:757 enters ensure_prepared, environment/podman.rs:1496–1511
supplies false, and environment/podman/build.rs:540–546 stamps the current version and source. With a usable host the
reason outranks ready in crates/gui/farhelm-gui/src/launcher/view/placement.rs:403–404 and
settings/recipes/places.rs:408–429. R-XAA0M addresses explicit Rebuild publication only.

Suggested bucket: other, misleading recovery information. Confidence: confirmed by static inspection.

Possible coverage: R-Y8CT1 accepts ambiguity for stale preparations only.
