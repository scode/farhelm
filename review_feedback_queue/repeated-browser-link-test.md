# Browser-check test can pass with repeated-link suppression removed

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A regression that needlessly replaces the user's open notice when the same link repeats could escape the test.

## Details

### Source from `ssh/f3`

Change under review: 183f3b1673eaedf8edeaf231b60823998df37356

Location: `crates/farhelm-helm/src/ssh_sign_in/tests.rs:904-920`

crates/farhelm-helm/src/ssh_sign_in/tests.rs:904-920 sends the repeat and new link together, then expects a single
close/open. ssh_sign_in.rs:688-699 processes complete lines in one read without yielding, publishing only the latest
value via watch. Even if every repeat sent a notification, the receiver at :836-849 can see only the final link when
both arrive in one read. Test repeated-link suppression directly at the reader by marking the first value seen, sending
only a repeat and awaiting reader completion before checking for change.

Suggested bucket: other, coverage gap. Confidence: confirmed by source for a combined read.

Possible cover: none

Proposed drop: none
