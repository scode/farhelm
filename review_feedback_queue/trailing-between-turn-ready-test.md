# The between-turn form test can pass with a visible Ready or a missing accessible status

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

A regression that leaves a waiting question looking idle or unnamed could pass the new test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-2/f3` at `crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:605-607`.

crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:593–608 promises the visible and spoken line both distinguish a
question from Ready. Nonempty painted text permits Ready itself, while the negative is_some_and accepts no accessible
name. Check the waiting words in both outputs after minimizing, requiring a name. Verify by comparing these predicates
with the assertions for idle status in tests.rs.

Suggested bucket: other, coverage only.

Confidence: confirmed from assertions, no execution.

Possible cover: R-F20D9 and R-S4ME6.

Proposed drop: none
