# An earlier marked Suspend can erase the explanation for a later Stop and suspend while Hosts is open

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Someone who follows a marked Suspend with Stop and suspend, then opens Hosts, can return to a suspended container with
no indication that Stop never went ahead.

## Details

### Source from `bulk-actions/l10`

Change under review: 20e74dede443cbd4aa210371b35380d3f545ce1d (incomplete reporting fix, clearing predates it)

Location: `crates/gui/farhelm-gui/src/session_list/bulk_environment/dispatch.rs:133-159`

In crates/gui/farhelm-gui/src/session_list/environment.rs:66-70 a container can remain connected during the first
Suspend's SSH check. bulk_environment.rs:80-108,207-221,541-548 and marking.rs:572-599 allow a second marked action
after the first activity read ends, before the phase changes. The in-flight key is checked only at reservation
(bulk_environment.rs:369-390). Open Hosts while the second read is outstanding. Its callback at :594-601 writes the
#6308 not-started explanation for the still-marked session. The first Suspend then succeeds.
bulk_environment/dispatch.rs:133-159 forgets the same key's line on success, even though admission already cleared prior
failures (../operations.rs:1159-1169,1386-1398). The explanation never reaches the returning user
(CONTRACT/session-list.md:475-478 R-KS7NC). Check this reply order with the setup in
bulk_environment_tests.rs:1450-1486. Preserve newer feedback when settling the old request, clearing only its own
outcome. Timing verified in crates/farhelm-helm/src/environment/podman.rs:951-958 where inspect and ownership checks
precede lifecycle.rs:157-197 publishing the transition. GUI launcher/launch.rs:263-266 checks launches only.
operations.rs:313 and helm ui_channel.rs:1080-1109 allow the subsequent activity read to finish while the provider is
checking.

Suggested bucket: other, specific concurrent actions and feedback loss. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
