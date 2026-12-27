# Setup summary tells callers to remind users while the snapshot catalog is still unknown

Reviewed commit: 6e5b37ca5b6423183ab08235e0dab403db733fc2

## TLDR

Following the short rule could make someone who already built a sandbox see a misleading registration reminder each time
the launcher opens.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `templates-1/f2` at `CONTRACT/environments-sandbox-sessions.md:39`.

R-DHHS2 at CONTRACT/environments-sandbox-sessions.md:39-41 says once both keys are there to remind until a recipe has a
built snapshot. With keys loaded and the catalog still pending, that directs a reader to remind until seeing a snapshot.
Lines 295-299 explicitly wait for the catalog and require account errors to take precedence.
crates/gui/farhelm-gui/src/launcher/view/placement.rs:381-396 and launcher/sandbox_view_tests.rs:350-360 suppress the
reminder with an outstanding or unreadable catalog. Make the summary specify a successful catalog read with no snapshot
and give account read failures precedence. This is a spec correction separate from l4's refresh behavior.

Suggested bucket: other, summary can misdirect an implementation, initial catalog wait works in source.

Confidence: confirmed by text and source.

Possible cover: none

Proposed drop: none
