# A failed read during row confirmation can leave accepted cleanup without removal tracking

Reviewed commit: 5e79128d8ba00e41acbca9c422d261e51e204e1c

## TLDR

Trash can stop checking a host that accepted deletion and miss a subsequent failure until reopened. The row question now
permits confirming while the host is being read.

## Details

Review navigation-6/l8 at 5e79128d8ba00e41acbca9c422d261e51e204e1c

In crates/gui/farhelm-gui/src start with a capable idle host. An unrelated session archive advances its epoch
(crates/farhelm-helm/src/sessions.rs:5406-5413). Under the row question trash.rs:295-305,317-339 starts a refresh.
Confirming now bypasses the pending test via trash.rs:672-687 and trash/listing.rs:513-536. Parent trash.rs:544-562 only
sent from a settled row. A failed list can answer before the delete on the same connection (helm
sessions.rs:451-485,531-547, supervisor service/core.rs:6546-6559,6582-6598 uses separate browse workers).
trash.rs:396-414 replaces the listing with an error while removing is false. On acceptance trash.rs:795-804 either skips
applying it if another read has finished, or calls trash/listing.rs:322-330 which returns without marking removal
because the listing is Err. The acceptance epoch prompts a read, but if that also fails the timer is never armed. A
successful later read would settle this normally. Preserve capability from Before.listing at trash.rs:205-211,
distinguish a newer successful read from an error, and retain the accepted removal state and recheck schedule through
errors. Check the sequence against trash/dialog/tests.rs:464-486, which stops at dispatch in the pending case. The
shared completion logic predates the patch for bulk operations. The new exposure is a row confirmed during a read.

Suggested bucket: other, requires two failed list answers around a successful delete. Confidence: confirmed by source
for that reply sequence.

Possible coverage: session_list/CONTRACT.md R-BTF02, R-63DS4 and session_list/INTERNALS.md R-RN38S. environment-1/l1
concerns non-report replies after disappearance, not accepted removal.

Ordering check: crates/farhelm-supervisor/src/service/core.rs:6639-6661 holds browse permits across timeout, whereas
6582-6585 deliberately lets deletes proceed independently. The first listing can already be near the helm deadline when
the row is confirmed. Its timeout releases the gate with time remaining for the delete. The failed listing cannot
advance the notice epoch via crates/farhelm-helm/src/notices.rs:587-612. The acceptance epoch at sessions.rs:545-547 and
flush at ui_channel.rs:1232-1250 do prompt a new read, but trash.rs:408-414 will still leave polling off if it fails.
Reopening, reconnecting or another epoch can restore visibility.

## Review through e9b79ca5 (trash-1/l9)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

A failed refresh can leave an accepted Retry without automatic checks for completion or a new failure.

Review report trash-1/l9 on 0b34cb37e7cb4d1257e566db8c829c3d42017a03 adds pending progress over an inherited ordering
gap at 21c2cdfb1e650bedba1a874a9082e7a8cb0231ea.

Pass 4 resolves the missing ordering premise. Under crates/farhelm-helm/src/, the production UI uses api_router and the
manager feed (ui_channel.rs:1288-1295). Delete is inside the owned route group (lib.rs:636-639,1010,
middleware.rs:53-61, lib.rs:1920-1924). The router awaits a spawned handler, which itself awaits a separate task
(sessions.rs:514-545,4976-4981,5020-5025). The inner task publishes the epoch, wakes the feed and releases the gate on
return. The outer handler can remain scheduled but not yet polled. While its reply is pending, ui_channel.rs:1228-1239
can independently send the new host epoch (hosts.rs:382). Trash refresh runs outside ownership (lib.rs:1015-1029) and
can acquire the now free gate (sessions.rs:440-474). A supervisor listing error
(crates/farhelm-supervisor/src/service/handlers.rs:3480-3483) returns without notice observation or another epoch. With
the outer Delete handler still pending, ui_channel.rs:1208-1227 can complete the unordered read first. The atomic flush
at :1243-1257 applies separately to each completion. Neither reordered wire messages nor a timeout is needed.

Under crates/gui/farhelm-gui/src/, follow trash/dialog/tests.rs:563-603 with that failed refresh on an otherwise idle
host. trash.rs:397-419 clears loading and retains removing=false. Lines 807-816 clear pending IDs but skip acceptance
because the serial changed. Lines 834-835 skip another read. R-BTF02 in session_list/CONTRACT.md:398-404 makes a
successful refresh authoritative. Restore the host removal mark from the capability in before.listing and schedule
periodic rechecks if the intervening refresh failed. Cover both refresh outcomes.

Suggested bucket: other, delayed status until another read. Confidence: confirmed source-permitted interleaving,
contingent on delayed scheduling of the separately spawned handler. No observation of timing or frequency.

Possible cover: R-RN38S in crates/gui/farhelm-gui/src/session_list/INTERNALS.md:178-185 omits duplicate immediate reads,
not tracking under R-BTF02 and R-63DS4.

Proposed drop: none
