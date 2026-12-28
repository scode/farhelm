# A parked session can miss its immediate retry when a cut listing intervenes before remount

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Open a background session while its host is offline. If the host’s first list omits it and the next includes it, the
session can keep waiting up to 30 seconds to reconnect even once shown again.

## Details

### Source from `reconnect/l8`

Change under review: 46468490ebbaf63183af80eb82da916576c6bcde (incomplete fix for the deferred return path, pre-existing
delay)

Location: `crates/gui/farhelm-gui/src/session_pane.rs:657-678,757-763`

Confirmed the missing-row transition. Paths under crates/gui/farhelm-gui/src. With submitted work still pending,
session_pane.rs:803-847 parks the set. Selecting it while stale leaves it parked (:630-642). A capped listing can remove
the row while preserving selection (session_pane/carried_tests.rs:360-406), and session.rs:311-318 does not prove
deletion. For that push both session_pane/card.rs:143-145 and session_pane/unavailable.rs:133-140 return false. The
follower distinguishes no row from stale (session_pane/card.rs:368-378,398-419 and session_pane.rs:561-563). The set
cannot mount, but session_pane.rs:757-763 clears stale without calling reconnect_now. When a newer session is removed
and the row fits again, :657-678 brings the set back without the stale initialization at :425, so a still-sleeping
stream gets no nudge. Compare terminal/set/tests.rs:7590-7625 with an intervening cut while selected. Mark every actual
parked return as needing a retry, including this second bring_back site. Additional route check:
crates/farhelm-helm/src/ui_channel.rs:664-679 and GUI session_list/selection.rs:131-151 confirm capped omission
preserves selection. Use a truncated unfiltered listing with the session previously last at the cap.
terminal/set.rs:1662-1673,1735-1738 performs no retry on its own.

Suggested bucket: other, rare temporary delay.

Confidence: confirmed by source conditional on two pushes within the retry wait. No timing observed.

Possible cover: R-58N4A CONTRACT/session-view.md:237-245. Distinct from recovery/l11 because this set has no mounted
card placeholder.

Proposed drop: none
