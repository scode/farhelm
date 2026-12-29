# The child elapsed-time test forces a repaint and can miss a missing clock after the parent turn ends

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

The test can stay green if a child’s elapsed time stops updating on its own once the main turn ends.

## Details

Review codex-7/l11 at 4202cc9c28b46500c00eb1f7758f80980186f53e

Under crates/gui/farhelm-gui/src/, direct_agent/tests/pinned_time.rs:52-53 checks a seconds handle while the root turn
already needs one. After turn_one_done at :71, :75 uses direct_agent/tests.rs:36125-26 check_times, which calls
test_support.rs:829-832 frame and explicitly redraws. ticker.rs:531-538 reads advanced time on that draw even without
any subscription. Removing child_clock from direct_agent/view.rs:12491 would still give 0:11, and :87 checks zero only
after removing the child. The other attachment test at :110-115 likewise checks zero only after disconnect. Assert (1,0)
while only the child remains, and inspect the last automatic frame with motion reduced before requesting a draw. See
direct_agent/CONTRACT.md:902-914.

Suggested bucket: other, regression coverage only Confidence: confirmed by source

Possible coverage: none
