# The pause test types at the same clock instant as the send, so a restart on typing passes

Reviewed commit: 5fb7c4acd1cc918b52ef17057b21a7127ee8b30c

## TLDR

A regression that extends the answer delay every time someone types could pass the test intended to catch it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-1/f2` at `crates/gui/farhelm-gui/src/direct_agent/tests.rs:6459`.

crates/gui/farhelm-gui/src/direct_agent/tests.rs:6440-6463 in
the_pause_after_a_message_holds_clicks_and_alt_digits_and_lets_typing_through types x without advancing the test clock
then advances a whole ASK_GUARD. Even a fresh timer at x expires by the assertion. Advance part of the guard before
typing and only the remainder afterward. Check readiness at the original deadline.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
