# Late screen-reader test never checks that the table link actually opened

Reviewed commit: 2e3fa03a12fd9364cd807bc0cc5788645ec0e801

## TLDR

The accessibility comparison can pass with an ignored click on both sides, leaving the promised post-open state
untested.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-2/f1` at `crates/gui/farhelm-gui/src/direct_agent/tests/reach.rs:565`.

Under crates/gui/farhelm-gui/src/direct_agent/, tests/reach.rs:530–611 compares two trees and checks panning, but the
link step only clicks a point. tests/rendering.rs:223–225,533–540 supplies ordinary printed web addresses and only
verifies that a point lies inside the viewport. Partial links are inactive, and a resize can hold a link back.
tests.rs:14660–14666 does not check the click outcome. A successful open goes to cx.open_url (links.rs:1437–1441), which
is outside the compared tree. Require the expected opened_url in both traces, or use a differing Markdown label and
assert its disclosed text if the intended state is an expanded destination inside the table. Verify by tracing how a
no-op click affects the comparison.

Suggested bucket: other, test coverage only.

Confidence: confirmed missing assertion by source, no claim the current click is ignored.

Possible cover: none

Proposed drop: none
