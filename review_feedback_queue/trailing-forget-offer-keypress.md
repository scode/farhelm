# A delayed Forget offer disappears entirely if the user presses a key during the check

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

A user who tabs within the removal dialog during a slow check must start over and wait without interacting to ever reach
the offer.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/f1` at `crates/gui/farhelm-gui/src/hosts/forget.rs:93`.

CONTRACT/keyboard-focus.md R-V4P1S requires a moved-on result to remain reachable in context or via a clickable notice.
crates/gui/farhelm-gui/src/hosts/forget.rs:93-97 ignores ask’s return and retains no offer.
hosts/forget/tests.rs:258-268 asserts that Tab opens nothing, but never checks for an action to retrieve the result.
hosts/remove.rs:405-414 starts the check and keeps only the original refusal. Keep a host-scoped action to open the
returned offer without stealing focus, invalidate on disappearance/reset and retain confirmation checks. Verify Tab
followed by explicit retrieval without repeating Remove.

Suggested bucket: other, repeated waits and keyboard usability

Confidence: confirmed (source inspection only).

Possible cover: none

Proposed drop: none
