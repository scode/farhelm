# After an environment launch has failed, its progress keeps showing the failed step as running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A launch into a new sandbox or container has failed, for example because Farhelm could not connect. Farhelm then deletes
the new machine. Until that ends, the progress pill still shows "Starting Farhelm in the sandbox" with rising seconds.
The reason appears only afterwards. If Tensorlake answers slowly, that can take a minute or more, and no other session
can be started meanwhile.

## Details

`finish_session_launch` (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1322-1366`) keeps a copy of the run as
it is, waits for `forget_host_locked`, and only then marks the step and the run failed. The pill draws the first step
still marked running (`crates/gui/farhelm-gui/src/launcher/pill.rs:130-147`). Each Tensorlake call in the deletion has
its own limit and the wait for termination has another 30 seconds; a Podman command has 30 seconds.

Fix: before the cleanup, give the step a message such as "The launch failed: <reason>. Deleting the sandbox." and keep
the run running until the cleanup ends, because its outcome decides the final text.

Confidence: confirmed from source. Suggested bucket: `other`, because the reason does arrive.

Possible cover: R-DS5H8 describes the cleanup and R-XVXMX the step names. Neither accepts showing a failed step as
running.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
