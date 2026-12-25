# A container launch started during a rebuild fails with it, although the previous image still works

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds a package to a container recipe, presses Rebuild, and launches a session with that recipe while the rebuild
runs. The launch waits for minutes. The package name was wrong, so the rebuild fails and the launch fails with its
error. Settings says that new sessions use the previous image, and launching again works at once. The launch error does
not mention that.

## Details

`ensure_prepared` (`crates/farhelm-helm/src/environment/podman.rs:1354`) uses the recorded image only when no job is
running. Otherwise it calls `wait_for_preparation` (line 1276), which returns the job's error unchanged. The test
`launch_joins_rebuild_and_only_success_replaces_the_working_pair` pins that the launch gets the rebuild's error while
the old images stay recorded and usable.

Fix: after a failed rebuild, look again for a fresh recorded image and use it, saying so in the progress. At the least,
add "The previous image still works. Launch again to use it." to the error.

Confidence: confirmed from source. Suggested bucket: `other`, because it needs a launch during a rebuild and a second
try works.

Possible cover: R-Y88XN says that launches during a Rebuild wait for its outcome and that a failed Rebuild's error
reaches them. Its detail gives no reason and does not call this accepted. Waiting for the rebuild is reasonable; failing
with it is the complaint, so a fix changes that rule.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.

R-0YRVA says that new sessions use the previous image until the new one is ready, which supports the fallback. Where no
fresh matching image exists, the launch should go on returning the build's error as it does now.
