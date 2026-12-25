# Launch says to choose another host while the chosen host is resuming

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user resumes a suspended sandbox or container in Hosts, opens New straight away and picks that host. While the host is
still resuming or connecting, Launch answers "Choose a connected host before launching". The user already chose the
right host, and the message sends them to look for another one. If they had not pressed Resume first, the same Launch
press would have woken the host, waited for it and started the session.

## Details

`can_wake` (crates/gui/farhelm-gui/src/launcher/request.rs:522-527) accepts only the states in which Resume is offered.
Those are Suspended, and Stopped when the host is not waiting for a place
(crates/gui/farhelm-gui/src/hosts/offers.rs:450-459). A host that is already resuming, suspending or connecting falls
through `host_refusal` (crates/gui/farhelm-gui/src/launcher/request.rs:531-554) to its last answer, "Choose a connected
host before launching" (line 550). The test `a_host_already_changing_refuses_launch`
(crates/gui/farhelm-gui/src/launcher/wake_tests.rs:945-961) pins this for Suspending and Resuming.

Not starting a second, competing Resume is sensible. The defect is the advice. The smallest fix is to give these states
their own words, for example "This host is still resuming. Launch once it is connected." A larger fix lets the launch
join the wait that the launcher already has for a host it wakes itself.

The plan `plans/queue/sandbox-setup-recovers.md` keeps the present refusal for a sandbox whose first setup never
finished. That host cannot connect, so a fix here must not promise that waiting helps there. Rule R-6J06Y covers a host
that becomes busy during the launch's own wake, and says nothing about one that is already changing when Launch is
pressed.

Confidence: confirmed from source and the pinned test; not run. Suggested bucket: other, because waiting solves it and
nothing is lost.

This entry came from the whole-product user-experience review.
