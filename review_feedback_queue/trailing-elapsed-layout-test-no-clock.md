# The layout stability test never makes the current tool’s elapsed time appear

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

A layout jump when a slow tool first gets its own clock could pass the new test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-2/f2` at `crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:670`.

crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:654–684 claims to cross the tool-time threshold but dates only
the turn. tests.rs:12874–12885 sets started_at_ms to None for running_read, so R-3WY57 omits that clock. The final
inequality is satisfied by the turn clock alone. Supply a dated tool start and assert its time appears at six seconds
while comparing bounds.

Suggested bucket: other, coverage defect.

Confidence: confirmed by fixture and contract, source only.

Possible cover: tests/pinned_time.rs covers time formatting separately.

Proposed drop: none
