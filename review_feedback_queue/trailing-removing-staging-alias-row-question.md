# Removing a staging alias while a row question is open lets a synthetic delete leave the GUI

Reviewed commit: 5e79128d8ba00e41acbca9c422d261e51e204e1c

## TLDR

In a screenshot run, a confirmed Delete can send a request for a fictional checkout to the helm if the host loses its
staging alias before confirmation.

## Details

Review navigation-6/l7 at 5e79128d8ba00e41acbca9c422d261e51e204e1c

Under crates/gui/farhelm-gui/src, agent_startup.rs:383-396,543,585-594,618-625 requires synthetic entries never to be
sent, creates staged IDs by index and determines staging by current alias. An external alias edit keeps the connection
(crates/farhelm-helm/src/manager.rs:2489). trash.rs:289-305,317-339 starts the real read but retains the synthetic list
until reply. trash/listing.rs:449-461 keeps the question open while pending and 513-536 deliberately skips the pending
check at confirmation. trash.rs:672-687 then accepts the old ID, while 702-749 checks only the new alias and submits it
as real work. Compare parent trash/dialog.rs:508-534, where a row acted immediately under the settled-list guard. Bulk
already had a waiting question. Check trash/tests.rs:535-589 which keeps the alias throughout. Preserve staging
provenance in the frozen target and reject staged requests locally even after renaming, or invalidate the staged listing
and question on a staging transition.

Suggested bucket: other, agent/test builds only. No real folder loss established. Confidence: confirmed by source for
GUI dispatch during the pending read, not for any deletion.

Possible coverage: none

Further source checks narrow the impact. Parent trash.rs:544-562 rechecked entry_target immediately.
agent_startup.rs:488-490 matches the current alias only. The new dispatch serializes the frozen ID at trash.rs:828-839.
crates/farhelm-helm/src/sessions.rs:530-541 checks incarnation after waiting for the list but does not compare its
results, and client.rs:3597-3606 sends the IDs through. crates/farhelm-supervisor/src/service/core.rs:6573-6598 and
checkout_trash.rs:657-689 refuse an unknown ID without removing files. The defect is sending the synthetic request, not
file loss.
