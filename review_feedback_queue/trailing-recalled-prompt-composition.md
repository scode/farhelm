# Cancelling composition on a multiline recalled prompt still changes what Up does

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After cancelling input at the end of a recalled multiline message, Up moves within the message instead of recalling the
next older one.

## Details

Review report drafts-1/l6 on 056c18e15c6c90121b53fcb7b2fdbb3f9a2ad383 (incomplete fix, movement check predates it).

Source only. In crates/gui/farhelm-gui/src/direct_agent/view.rs:2837 the recall stores the end offset. The observer
registered at 12984 calls composer_moved at 6897-6904 even during preedit. Kit gpui-base 1.1.0
src/input/base/state.rs:6111-6144 puts the selection after the provisional text and notifies. That clears recall_caret
permanently even when the original selection returns. The new cancellation path at view.rs:7199-7212 preserves the walk
but doesn't restore that marker. With another older entry, 6885-6892 now gates Up to the first displayed row despite no
committed edit or user movement (CONTRACT/direct-agents.md R-ATSYP). The new single-line test checks Down at the end,
which works either way. Check the same contract with two entries and a multiline newest entry, and preserve recall_caret
during marked updates until the final selection is known.

Suggested bucket: other, extra navigation for an IME user. Confidence: confirmed by source.

Possible cover: R-ATSYP, R-F8PMQ.

Proposed drop: none.
