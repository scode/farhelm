# An environment launch waiting behind other setups does not say that it is queued

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Update all with four or more hosts and then launches into a new sandbox or container. Only four such jobs
run at once, so the launch waits, which can take minutes. The progress pill says that it is launching and counts
seconds, and names no step. In Hosts every step is pending. Nothing says that the launch is waiting for other work.

## Details

The run is published as running with all steps pending (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:546`)
before its task waits for one of the four slots (line 578). Add host does the same (lines 1177 and 1197). The pill names
a step only when one is running (`crates/gui/farhelm-gui/src/launcher/pill.rs:130-147`).

Fix: publish a message such as "Waiting for other setups and updates to finish" on the run until it has a slot, and show
it in the pill and in Hosts.

Confidence: confirmed from source. Suggested bucket: `other`, because it needs five jobs at once and ends by itself.

Possible cover: R-WWEPC says that "Waiting behind a full provisioning limit of the same kind is accepted and not a
defect". That accepts the wait. It does not say that the user need not be told, and R-E733N asks the pill to show "any
waiting explanation".

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
