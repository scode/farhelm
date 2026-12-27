# Strip click test promises a double-click control beside the strip but only checks triple and Alt clicks there

Reviewed commit: 0453899382f7cfe1bcecb03e20dda8b3d715eb0b

## TLDR

The test can pass if double-click selection stops working beside the messages.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/f1` at `crates/gui/farhelm-gui/src/terminal/attached/tests.rs:11536`.

In crates/gui/farhelm-gui/src/terminal/attached/tests.rs:11530-11565 the stated positive control is “while each does its
work just beside the strip.” Counts 2 and 3 are tried over it, but only Alt and count 3 beside it. A handler suppressing
count 2 everywhere in that row satisfies every assertion. Add a beside count-2 control with a fresh clipboard and assert
the selected word. Source inspection only.

Suggested bucket: other, test coverage.

Confidence: confirmed.

Possible cover: other generic double-click tests do not establish the adjacent control.

Proposed drop: none.
