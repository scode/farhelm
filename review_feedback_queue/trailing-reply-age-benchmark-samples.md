# The benchmark for every reply age gaining a digit times ordinary redraws in at least two of three samples

Reviewed commit: e74e91763143d0d37d5605bc0b3fa7b1d6a033e8

## TLDR

The reported median misses the cost of remeasuring many replies at once.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `render-1/l1` at `crates/gui/farhelm-gui/src/direct_agent/tests/rendering.rs:738-752`.

In crates/gui/farhelm-gui/src/direct_agent/tests/rendering.rs:738-752 setup subtracts 599900 ms from the current
scheduler time. tests.rs:31903-10 pins only the zone. view.rs:6517-20 subtracts separately truncated seconds, so the age
is already 600 s unless setup starts in the last 100 ms of a second. step_after at tests/rendering.rs:569-583 drains
setup before timing. Each pulse advances 100–300 ms (303-313, ../ticker.rs:78-81,531-539). Thus at most one of three
consecutive setups starts in that last 100 ms. Check by tracing integer seconds and HeightsLearned for each sample.
Align the simulated clock before each setup and assert the transition per sample.

Suggested bucket: other, misleading maintainer benchmark only.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
