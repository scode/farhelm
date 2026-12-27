# Forget dialog tests miss a missing recipe and omitted recovery advice

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

The tests could pass if the question left out a recipe that would still be forgotten, or stopped telling users how to
recover.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/f5` at `crates/gui/farhelm-gui/src/hosts/forget/tests.rs:128-232`.

crates/gui/farhelm-gui/src/hosts/forget/tests.rs:36-45 supplies dev and rust nightly. Lines 128-194 claim every recipe
but check only rust nightly and the list label. The payload test checks both names independently of rendering. Skipping
the first recipe in display would still pass. Lines 200-232 require sign-in guidance and the possibility the recorded
machine is running, but compare only the preceding sentences. Assert each distinct list item's exact text (dev also
occurs in the destination), and the actionable parts of both messages. R-S6JK2 requires naming the list.

Suggested bucket: other, coverage only.

Confidence: confirmed by assertion inspection.

Possible cover: none

Proposed drop: none
