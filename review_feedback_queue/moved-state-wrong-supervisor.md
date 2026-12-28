# A moved state folder can make uninstall stop a different running supervisor whose sessions were never checked

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After a folder move, uninstall can stop the host service even though Farhelm checked the sessions of a different
supervisor started by hand.

## Details

### Source from `uninstall/l5`

Change under review: f23899ea869f70fba00cb927a296f56ff6604f14

Location: `crates/farhelm-helm/src/provisioning/service.rs:2972-2974`

Corrected test location at range end. The service may still hold its original directory after a symlink used at startup
is repointed to the hand-started supervisor's directory. The lock follows the original opened file
(crates/farhelm-supervisor/src/service/core.rs:1486-1507). For an entry registered to the hand-started supervisor using
the managed binary, both its session list and fresh identity probe pass (provisioning/service.rs:2663-2703). The probe
echoes the requested directory (backend.rs:3132-3137). Linux inspection takes argv (backend.rs:4145-4148) and resolves
it today (3775-3804), so both sides now resolve identically even on repeated planning. The service stop is still
addressed to the other process. Compare the actual service process to the supervisor answering, or verify the running
process still holds the lock in the compared folder. The alias test in provisioning.rs:10520-10544 assumes current
resolution proves identity.

Synthesis checked the stop path. backend.rs:3928-3936,3973-3979 stops the unit by name after daemon reload, before
examining the connected folder's hosts. This can signal the wrong process group independent of the later socket cleanup.
An unedited service with an ancestor symlink moved after startup suffices. R-8PRTJ does not cover it. The distinction
from actual observed loss matters per spec-lore/crates/farhelm-helm/src/provisioning/HISTORY.md:110-115.

Suggested bucket: highest, can stop unchecked processes. Confidence: confirmed for false match by source given a
redirected folder with the original process still running. No runtime observation of session loss.

Possible cover: R-Y1A56's momentary failing start does not cover two established processes. R-SJSYW concerns later
session starts.

Proposed drop: none
