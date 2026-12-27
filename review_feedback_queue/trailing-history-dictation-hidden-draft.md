# A recording finishing during composition over a recalled entry silently appends its instruction to the hidden draft

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

While the user composes text with an input method on a recalled message, a finishing recording can add unexpected words
to their original draft and omit the promised explanation.

## Details

The reviewer traced this behavior to an earlier change, 2c9ee46870f3ab5e86884c91f4acd230e51c1e0b. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 2c9ee46870f3ab5e86884c91f4acd230e51c1e0b. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `clear-2/l4` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:5824`.

Commit `2c9ee46870f3ab5e86884c91f4acd230e51c1e0b`, pre-range walk branch retained by
13532e25a4943900a29df935682896f47726cf39.

Additional source verification at gpui-base 1.1.0 src/input/base/state.rs:6057-6061,6112 confirms marked input emits no
Change before commit. GUI view.rs:5781,5071-5101 saves the modified hidden draft. Trace the changed voice test in
crates/gui/farhelm-gui/src/direct_agent/tests.rs:10841-10869 with composition beginning after Up and before upload
completion. Marking does not report a change (view.rs:5001-5004, tests.rs:10941-10973), so view.rs:8836,5043 has not
ended the walk. The chip is added at 5766 and recording at 5798. Lines 5824-5833 append the instruction to walk.draft
and return before 5834-5840 checks marked input and explains the omission. CONTRACT/voice-dictation.md:55-57,359 and
:226 require only the WAV during composition. Check marked text before changing the walk, retaining chip and recording
without instruction. Cover the intersection of the two existing cases. Distinct from the filter itself.

Suggested bucket: other, unexpected draft change and missing explanation, no automatic send or established loss.

Confidence: confirmed from source for the stated order, no execution.

Possible cover: R-04EA0 describes the range when inserted during a walk, not an exception to R-27FD6.

Proposed drop: none.
