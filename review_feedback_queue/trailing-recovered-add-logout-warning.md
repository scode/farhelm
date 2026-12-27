# Recovering a failed Add as successful erases the warning that sessions may end at logout

Reviewed commit: 6351938646979d46facc6b5f575032304c4b9505

## TLDR

If setup starts the supervisor but cannot connect to it, discovering it on retry can make the completed setup say
nothing about a known lingering refusal or how to fix it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-2/l14` at `crates/farhelm-helm/src/provisioning/service.rs:4006`.

Under crates/farhelm-helm/src/provisioning/, plan.rs:850-870 starts the unit, tries lingering and then attaches.
service.rs:4086-4096 saves a Degraded step before a failed attach. Registration on later discovery calls
resolve_failed_add_discovery at :1522-1527. At :4003-4013 it replaces the run message and every non-Completed step,
including Degraded, with use-as-is text. Discovery did not enable or verify lingering. This older recovery branch misses
the newly required R-QS055 warning. Preserve degraded steps and include their messages alongside discovery in the
completed run. Check provisioning.rs:7105-7175's recovery path with the refused outcome of :7507-7551 and a failed
attach.

Suggested bucket: other, missing recovery guidance following a specific partial setup. The initial question does warn
and no loss caused by the status alone is established.

Confidence: confirmed by source

Possible cover: R-5JEKM allows using the supervisor as-is, not erasing a known warning on the same run.

Proposed drop: none Discovery verification: service.rs:4175-4191 retains earlier step outcomes and recommends rerunning.
The real attach can fail after enable, including SignInNeeded at :4410-4414.
crates/gui/farhelm-gui/src/hosts/setup.rs:723-733,772,819 sends the registered SSH rerun through discovery.
hosts/progress.rs:674-679 shows degraded messaging, which the Skipped replacement loses. The existing recovery test
fails earlier at daemon-reload and asserts completion and the busy claim, so cannot catch this.
