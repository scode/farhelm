# A container's session host cannot be shut down and kept

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has several containers on one machine and wants the memory back from those not in use, without losing their
files. Suspend freezes the processes but keeps their memory. Delete removes the files. If they run `podman stop` on the
machine, Farhelm starts the container again by itself.

## Details

Bucket: `other`. A missing feature with a clear need; nothing misbehaves.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`lifecycle_verb` (`crates/farhelm-helm/src/environment/podman.rs:1848-1856`) knows only pause, unpause and start. The
automatic start of a stopped container is in `crates/farhelm-helm/src/manager.rs` (around 5365-5450), and its state is
reset at each connection (5101), so a container that was stopped by hand is started again.

Fix: add a Shut down action that warns that running processes end, remembers the choice, and holds back the automatic
start until the user presses Resume or Start.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-BNK7N says that Suspend keeps memory. R-3B3G0 says that the automatic start also covers a container
stopped with `podman stop`. Neither says that a missing shutdown is accepted. TODO.md has no entry for it.
