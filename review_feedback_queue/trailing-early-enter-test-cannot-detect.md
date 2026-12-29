# The early Enter test cannot detect a duplicate local browser open

Reviewed commit: 6d0fd91e08580200f3c4bc6e891e7b65b84c8821

## TLDR

A regression opening the same browser tab twice on held Enter could pass the test for a single open.

## Details

Review chat-8/l6 at 6d0fd91e08580200f3c4bc6e891e7b65b84c8821

Source only. crates/gui/farhelm-gui/src/direct_agent/tests/web_menu.rs:118-144 presses fresh and repeated Enter before
presentation but checks only the resulting URL. vendor/gpui/src/platform/test/platform.rs:49,677 stores one
Option<String>. Two identical opens leave exactly the asserted value. The companion tunnel test at web_menu.rs:645-675
explicitly recognizes this limitation and counts helm requests, which local opens bypass. Further check against l4:
terminal/tunnels.rs:660-695 also coalesces the effect of a second activation via the busy key, so one request proves the
network outcome but cannot count menu activations. Count local open calls at the app's browser dispatch boundary and
assert one after presentation and release. No duplicate in production established.

Suggested bucket: other, test coverage gap. Confidence: confirmed by source.

Possible coverage: none
