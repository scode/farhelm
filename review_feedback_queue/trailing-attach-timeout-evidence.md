# SSH and sandbox Attach tests lose the step reached if their fixture waits expire

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A stalled setup gives the maintainer the same generic failure whether setup stopped before the connection check or
stalled publishing the result.

## Details

Review report provision-1/f3 on 6bbe909d6de31ecb7eeea06566d267032165a80d

Extended to the sibling sandbox test after checking its helpers. The supplied Test authoring review checklist requires
“When a wait times out, report whether the fixture premise still holds.” In
crates/farhelm-helm/src/provisioning.rs:9066-9082 the new SSH test injects an Attach failure. Its wait at 1664-1689
discards the last view after five seconds. The sandbox Add arm in provisioning/tensorlake_add_tests.rs:5431-5448 uses
finish at 333-345, which reports only “add run finishes”. Its launch arm at 268-281 prints the listing, but
crates/farhelm-proto/src/provisioning.rs:136-148 omits steps from Debug. Compare a run still uploading with one at
Attach. Both bypass the assertions after these waits. Report the accepted run id, current step ids and statuses, actor
state and whether the injection was reached while the fixture is alive. Keep the text out of Debug. This concerns test
diagnostics for failed-step placement in CONTRACT/hosts-provisioning.md:562-563 (R-ZCG2R), independently of the choice
of injection.

Suggested bucket: other, test diagnostics only.

Confidence: confirmed by source only.

Possible cover: Compared identity-2/f1. Only the SSH case shares provisioning.rs:1664-1690 with the Uninstall test
at 13078. Consolidate that helper change with a per-call Attach observation. The two sandbox waits above use independent
helpers and remain distinct.

Proposed drop: none
