# Opening work in a short chat can make the editor point to an already visible refusal

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reader who has never scrolled can get a second, uncertain message pointing to the bottom even while the agent's
definite answer is visible.

## Details

Review report chat-1/l8 on 7154ca7c50c10effdf629b33734fd9d3d745c04f

In crates/gui/farhelm-gui/src/direct_agent/view.rs:10617–10620 opening work clears following. At :14367–14374 that
persists during inspection even when the whole conversation fits (R-Q76YA). At :4728–4735 the setting hint uses that
flag alone, whereas INTERNALS.md:1028–1034 targets readers scrolled up. Trace an open short work group followed by a
model refusal as a Warning and the end of the settings wait. tests/action_notes.rs:887–903 uses an overflowing fixture
where the flag coincides with position. Check actual bottom visibility after layout before showing the hint, keeping the
inspection state intact.

Suggested bucket: other, redundant and potentially confusing guidance.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
