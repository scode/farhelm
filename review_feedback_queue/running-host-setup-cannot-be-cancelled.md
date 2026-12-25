# A running host setup or update cannot be stopped

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts setting up a host over a slow connection, or notices that it is the wrong machine. There is no Cancel. The
host's Remove, Uninstall, Retry and Settings are unavailable while the run goes on, and an upload that still moves has
no time limit. Quitting Farhelm is the only way out, and that also closes everything else in the window.

## Details

`run_section` (`crates/gui/farhelm-gui/src/hosts/progress.rs`, about 560) draws a title, the steps and Collapse. The
helm has no route to cancel a run; the only cancel in `crates/farhelm-helm/src/provisioning` ends an SSH sign-in
attempt. `offers()` (`crates/gui/farhelm-gui/src/hosts/offers.rs:563-635`) makes Remove, Uninstall, Retry and Settings
wait for the run, and the helm refuses a removal meanwhile (R-09A25).

A test, `removal_refuses_during_a_run_and_purges_after_it` (`crates/farhelm-helm/src/provisioning.rs`, about 7771), says
in its own comment that a run can sit in a throttled download or a stalled upload for a long time. The new program is
put in place by a rename (R-9SSMC), so stopping before the install step leaves the old one intact.

Verify: look for a cancel route beside the provisioning routes. Fix: a Cancel for the download and upload steps, at
least up to the install step.

Suggested bucket: `high`, because it is rare to need it, but a user on a slow link or with the wrong machine is stuck
for as long as the transfer lasts.

Confidence: Confirmed from source that there is no control and no route. How long a very slow transfer lasts was not
measured.

Possible cover: R-AZHTV explains why transfers have no overall limit. R-09A25 lets removal refuse while a run is going
on. Neither accepts that the user cannot stop it. The missing name for the download is covered by
`release-download-shows-no-progress.md`; the missing amount is a separate entry.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
