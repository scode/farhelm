# Unreadable-child tests kill their trees but never wait for the direct children

Reviewed commit: 8b4059722f723401e054df8caf4b50e230f2dc5b

## TLDR

Two test children can remain zombies until the test binary exits.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `history-1/l10` at `crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs:1365`.

Under crates/farhelm-supervisor/src/service/core/tests, failed_creates.rs:1186–1200 starts a std Child. At 1246–1256
only assert_reaped tries to wait, and neither iteration at 1348–1368 calls it. direct_agents.rs:9382–9405 kills the
surviving tree on drop without waiting for the direct child. A dropped std Child does not wait. Add bounded collection
after killing the survivors, including early failure cleanup.

Suggested bucket: other, test hygiene only.

Confidence: confirmed missing wait from source, no runtime observation.

Possible cover: none.

Proposed drop: none.
