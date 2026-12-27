# The diff summary forbids shortening shared lines that the detail and test require fitting silently

Reviewed commit: 58e25fd370c65289499c86b6a5c901406db2703d

## TLDR

The spec gives conflicting instructions for showing a short insertion next to a huge line. Following the summary could
add a false warning that part of the edit is missing.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `render-2/l3` at `crates/farhelm-proto/src/direct_agent/CONTRACT.md:51-54`.

Source review. R-BGGMT at crates/farhelm-proto/src/direct_agent/CONTRACT.md:51-54 says “only within its changed lines,
saying so in the call's body”. Lines 357-362 require keeping the shared line and allow cutting it identically on both
sides. For a 100 KiB neighbour and a short insertion, crates/farhelm-supervisor/src/direct_agent/transcript.rs:596-612
cuts inside that neighbour and returns false for lost changes. Lines 2343-2348 explicitly require no warning. This case
cannot keep the original neighbour within the side budget. Amend the summary to allow equal shortening of shared context
for tool events and require the notice only when changed content is lost. Keep permission requests exempt from clipping.

Suggested bucket: other, contradictory contract with no independent runtime failure.

Confidence: confirmed.

Possible cover: l2 concerns a distinct comparison result, but reconcile R-BGGMT together.

Proposed drop: none.
