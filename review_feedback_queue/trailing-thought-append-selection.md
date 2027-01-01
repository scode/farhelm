# Appending below selected thought text drops the selection when the drawer line count changes

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

While reading an expanded thought, a new line below the selection can cancel a drag or clear the highlight and disable
another Copy of unchanged words.

## Details

Review report selection-2/l16 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

CONTRACT/direct-agents.md:1120-1126 (R-85GG7) preserves the span on output appended below. Lines 1204-1207 (R-Z6HX9)
exclude separate counts from the selected text. Under crates/gui/farhelm-gui/src/direct_agent/, compare a thought with
two visible lines to the same thought with a third appended. transcript.rs:2812-2846,3473-3485,2604-2612 preserves the
second line and its identity, but changes the first line’s stat. Derived equality includes that stat at
transcript.rs:4522-4537. view.rs:2411-2416,9604-9616 treats the thought header as an edit, since only the outer work
summary is exempt. At 9637-9652 the selected body row is beyond the first difference, so neither branch preserves it.
Distinguish count-only changes on stable thought headers from changes in selectable content when checking append
eligibility. Keep measuring the new stat for layout. Cross-check against l4: the first differing row precedes the end
here, so view.rs:9641 short-circuits before the block check at :3002. Changing that block check cannot fix this case.
The cancellation is established, but whether a derived count update constitutes an edit above the selection remains a
contract question.

Suggested bucket: other, confined to selecting within a streaming open thought

Confidence: confirmed by source for the cancellation. The spec should clarify precedence for derived counts.

Possible cover: R-9AFFA in direct_agent/INTERNALS.md:640-643 drops edits through the selection. If a derived count alone
counts as such an edit, clarify this exception to the append promise.

Proposed drop: none
