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
