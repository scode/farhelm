# The first container quick launch after a restart is refused while its Podman check is still running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps a template that starts a container and presses its shortcut soon after starting Farhelm. No session starts.
The New session dialog opens with "Not launched. This host needs a Podman check". Nothing says that Farhelm is already
running that check, and the dialog has no button for one. The user may go looking for a Podman problem. Pressing Launch
again a few seconds later works.

## Details

`prepare_unseen` (`crates/gui/farhelm-gui/src/launcher/view.rs:356`) asks for every container host's check at line 382.
It then waits for the model catalog and the Tensorlake account, and later for the folder default and a checkout preview.
It never waits for the check. Its doc comment (lines 349-352) states the refusal as known behavior and gives parity with
the old app as the reason.

`container_reason` (`crates/gui/farhelm-gui/src/launcher/request.rs:175-186`) returns `NEEDS_PODMAN_CHECK` whenever
`checked_at` is empty. It does not look at the check's `refreshing` flag, which the push carries and which the
Containers page in Settings shows as "Refreshing". The helm keeps results in memory only, so no host has one after a
restart until something asks.

The test `a_quick_launch_asks_for_the_checks_and_comes_back_until_one_answers`
(`crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs:745`) pins the refusal. Its comment explains why the
check is requested, not why the launch does not wait. A person who opens New and presses Launch quickly on a cloned
container setup meets the same words.

Fix: let a hidden container launch wait, within a bound, for the chosen host's first result, as it waits for its other
reads. While a first check runs, say "Checking Podman on <host>" instead of asking for a check.

Confidence: confirmed from source for the refusal and the missing wait. How often the check answers after the other
reads was not measured; it takes several SSH commands. Suggested bucket: `other`, because a second press works.

Possible cover: R-CNTV1 and R-EKE6Y specify the background check and do not accept a refused quick launch.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
