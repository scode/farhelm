# A Stop card can drop the zero-tab protection while the changed count and warning are scrolled out of view

Reviewed commit: 58f15468136ee280c79563ebe6df94bccc1a3b63

## TLDR

A user can read that Stop will refuse to close tabs, scroll down to read about permissions, and approve after a tab
opens. The changed warning can stay offscreen while Allow becomes active and closes the new tab.

## Details

Review lifecycle-11/l4 at 58f15468136ee280c79563ebe6df94bccc1a3b63

Synthesis revision after comparison with lifecycle-1 f1/f3. Static analysis.
crates/gui/farhelm-gui/src/approvals/card.rs:145-175,194-205,231-250 puts the count and conditional warning before both
lengthy grant notes in a scrolling body with pinned answers. region.rs:475-482,573-600,625-631 keeps the scroll position
on the same ID and marks the entire updated request presented irrespective of fact visibility. region.rs:909-926 lets
End scroll to the grants. With a short body at the bottom and a new tab, model.rs:973-988 removes the no-tabs warning
above the viewport. The heading is unchanged and the grant notes remain conditional. After 700 ms the newly enabled
frame passes region.rs:603-619 even if the new terms never entered view. answers.rs:188-201 omits the guard,
crates/farhelm-helm/src/agent_requests.rs:647-663 dispatches unrestricted Stop. Compare R-G9KB0 and R-9BG71. Inspect
region_tests.rs scroll_keys_reach_the_stop_grants_from_copy_id together with
stop_facts_pause_every_answer_without_moving_the_bar. Neither checks a tab change while scrolled. Pin the current tab
consequence by the answers or require presentation of the changed condition before relaxing the guard, including
whole-region scrolling.

Suggested bucket: highest. The destructive condition last visible can be exceeded, losing a shell. Confidence: likely.
Source establishes the offscreen update and unguarded dispatch. Whether a scrollable but clipped replacement warning
counts as presented is the interpretive uncertainty.

Possible coverage: R-1K60C, R-ZGZWJ and R-4VRJV require current facts, scrolling and a pause but do not explicitly
accept weakening consent offscreen. lifecycle-1 f1 concerns the main run only. R-9BG71 expressly distinguishes it from
the tab guard. lifecycle-1 f3 concerns consent already covering tabs. CONTRACT/destructive-consent.md:286-297 says “Why:
the user cannot type into a tab while the question holds the keyboard.” The approval region leaves ordinary session
controls usable (R-WSGMQ), and the last visible specific terms in this case required zero tabs. The second commit adds
conditional, count-independent notes and End scrolling, not a persistent indicator of current consent. The heading
always names tabs, yet the specific zero warning qualifies that heading.

### Related report from lifecycle-1/f4

A user who read that Stop will spare their tabs can approve closing a newly opened shell without seeing the new warning.

Review lifecycle-1/f4 at 58f15468136ee280c79563ebe6df94bccc1a3b63 later change to
7e36d74d66cf663263853d939a310e25ba51cee9. Revised with the pinned answer layout and guard derivation.

crates/gui/farhelm-gui/src/approvals/model.rs:959–989 puts the count, scope and zero-tab promise in body facts.
CONTRACT/agent-cli-approvals.md:516–528 pins the answers and a generic overflow cue independently.
region.rs:477–481,580–619,627–631,709–714 retains scrolling for the same request, pauses and checks presentation of the
card, not visibility of the changed facts. Compare zero becoming one with those facts below the fold and a press after
rearming. answers.rs:180–192 no longer sends NoOpenTabs and crates/farhelm-helm/src/agent_requests.rs:650–660 allows
closure. region_tests.rs:492–522 checks only before redraw. Keep the protection until the revised scope is visible or
show the change beside the answers.

Suggested bucket: highest, a shell process can end beyond the warning. Confidence: likely, exact clipping depends on
layout.

Possible coverage: lifecycle-11 same concern. R-7KJS4 covers questions already warning of tabs. R-1K60C requires a
pause.
