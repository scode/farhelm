# The two-panel test cannot tell whether the new transfer uses the old selection

Reviewed commit: 25e8eba9fd0a6a1fdd150b2435289d46571e229f

## TLDR

Tests for reopening Settings would miss an export going to the old destination if the transfer starts at the right time.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `config-1/f4` at `crates/gui/farhelm-gui/src/settings/transfer_tests.rs:1552`.

Source only. crates/gui/farhelm-gui/src/settings/transfer_tests.rs:1505,1519-1527 and 1552-1563 feed the same
bundle_file() to both panels. One test checks request kind and the other only count. Neither distinguishes a deferred
use of the previous answer from using the new panel's path, despite the first test specifying whose answer is used at
1488-1492. Give the panels distinct paths and assert the fake request uses the second one in both cases.

Suggested bucket: other, test gap only.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none
