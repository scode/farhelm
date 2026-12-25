# One new container or sandbox launch blocks every other launch and cannot be cancelled

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Launching into a new container or sandbox takes over the whole app until the environment is ready. The first launch of a
recipe on a host builds an image, which can take many minutes. During that time New, Clone, Replace with, Restart with
and quick launch are unavailable on every host, even the user's own machine, and hosts cannot be added, updated or
removed. If the user picked the wrong recipe there is no Cancel; they can only wait. Someone who wants three sandboxes
has to come back for each one in turn.

## Details

The launch slot stays taken after the helm has accepted an environment launch, until its run ends. See the module docs
of `crates/gui/farhelm-gui/src/launcher/launch.rs` ("The launcher stays hidden and busy ... until that run ends") and
`launch::busy` (`launch.rs:229-235`). `entry::new_available` and `quick_launch_available` (`launcher/entry.rs:79-90`)
refuse on it, whatever host the next launch would use. `hosts::launch_in_flight` (`hosts.rs:1316-1321`) also counts it,
which stops Add host, Update, Remove, Uninstall, Retry and Adopt on every host; `session_list/attention.rs:732` greys
the sidebar's Update for it.

Durations: one image step may run 30 minutes (`IMAGE_WORK`, `crates/farhelm-helm/src/environment/podman.rs:33`). Typical
times were not measured. An ordinary launch on a slow host, by contrast, frees the launcher after the helm's 20 seconds.
The progress pill takes no input (`launcher/pill.rs` module docs), and no route or control that cancels a launch in
progress was found. Tests pin the behavior: `host_changes_wait_for_the_whole_environment_create` and
`a_completed_run_opens_its_session_only_then` in `launcher/environment_launch_tests.rs`.

Fix: once the helm has accepted the launch, release the slot and follow the run separately, as host setups are followed,
with the draft kept in case it fails. Limit the exclusion of host changes to the host involved. Separately, offer Cancel
while the environment is being prepared.

Confidence: confirmed from source for the block and the missing cancel. Suggested bucket: `high`, because it is met on
every new environment and stops the product's main action for minutes.

Rules that bear on it: R-S5F31 says that the pending launcher "cannot accept a second launch or be replaced with another
draft", and R-0762X that launches and host changes exclude each other; neither gives a reason or mentions waits of
minutes. R-X9EF2 was reworded in pull request 6178. It now lets only launches "that the launcher does not send" go ahead
on other hosts, so it describes the block on launches, without a reason. It still says that "host changes elsewhere"
proceed during a pending launch, which is not what happens. The fix has to settle that conflict. R-0QNVS and R-EDWSR say
only that closing the client does not cancel. The same pull request kept one launch at a time as a constraint. It also
lets several failed forms wait side by side, which a fix can use to keep the drafts.

Partly covered: the council decision `product-council/decisions/2026-12-24-no-silent-failures.md` expects that Update,
Remove and Sign in stay unavailable on every host while a session starts, now with a reason, and calls that small. It
does not discuss other launches being blocked, or cancelling.

Found by the whole-product user-experience review. Source reading only; nothing was run.

The helm itself allows four such launches at once (R-WWEPC), so the limit is the window's alone. A launch that fails
keeps the block until its cleanup has ended. The missing cancel is recorded separately in
`environment-launch-cannot-be-cancelled.md`.
