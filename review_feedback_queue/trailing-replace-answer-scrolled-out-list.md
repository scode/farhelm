# A Replace answer scrolled out of the list can take Enter before its new recovery card is shown

Reviewed commit: 2ae26b43862fadc1a53e51efdbe03ac0d3cbf1b1

## TLDR

Unverified after investigation. When another client collapses a group, Enter meant to bring a hidden Replace answer back
into view can instead confirm the replacement immediately.

## Details

Review agent-1/l6 at 2ae26b43862fadc1a53e51efdbe03ac0d3cbf1b1

Static cross-check resolves the lead. Under crates/gui/farhelm-gui/src,
session_list/lifecycle_tests.rs:3087-3118,3125-3157 show that wheel scrolling can leave Confirm focused but entirely
outside the list. session_list/replace_yolo.rs:429-452 checks that at key time only. Because the list is not a
registered scroll region, focus.rs:1876-1882 gives true even then. prompt.rs:1100-1115,1525-1550 caches this already
presented true by answer, with no surface identity. Group collapse is shared (CONTRACT/session-list.md:185,1095), so the
open interrupted session can lose its row without local input. session_list/replace_yolo.rs:174-189 and
session_pane.rs:1431-1446 move that same prompt with its focused answer into session_pane/card.rs:754-784. With enough
room for the answer on first layout, true reuses true. The row's key listener is gone and prompt.rs:933-960 has no new
wording to hold the key. GPUI can draw that update for Enter before presenting it (prompt/CONTRACT.md:219-223). Check
the move in lifecycle_tests.rs:3329-3357 with a roomy card, a scrolled-out focused Confirm and raw Enter before
presentation. Include actual list visibility in the cached offer or invalidate it on entry into the card. R-930QX
requires visibility on the last shown frame there.

Suggested bucket: other. An earlier-than-promised activation of the same previously reviewed Replace. No change of
target, launch or loss beyond the earlier confirmation established. Confidence: likely. Source establishes snapshot
reuse. Exact first-frame card fit and timing of the push versus key are unmeasured. A clipped first layout would capture
false and prevent this case. Qualification after checking the cross-client path:
CONTRACT/session-list.md:278-279,1095-1101 says collapse applies even under a pointer hold. prompt.rs:1724-1728 keeps
the same entity through the move, and focus/CONTRACT.md:324-329 separates virtual lists from registered scroll regions.
The unverified label is for the complete delivery sequence, not the boolean reuse. A presentation-aware check of the
first card frame with Confirm fitting immediately and the input dispatched before presentation would settle it. No
reproduction performed.

Possible coverage: R-5NHH8 allows some early input but R-YT23K preserves named guards. R-930QX accepts a partial answer
on a row, not a wholly invisible one moving to a card.

Possible overlap with TRIAGE_OUTCOMES.md at 6551db14 — trailing-replace-reveal-before-presentation.md (removed). The
removed decision concerned two presses on a row. Shared collapse can instead transfer cached visibility to a recovery
card before one Enter. R-930QX requires the last shown frame there and R-YT23K preserves named guards despite R-5NHH8.
First-layout fit and key timing remain unverified. Only earlier confirmation of the same reviewed terms is alleged. No
distinct further consequence established or live item to extend.
