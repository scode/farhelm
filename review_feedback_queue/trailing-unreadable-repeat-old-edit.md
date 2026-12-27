# A repeated start with unreadable replacement content displays the previous edit under the new title

Reviewed commit: 86970f9212de0c5101504c4c2c65b3b3e1d0772e

## TLDR

The transcript can attribute an earlier edit or path to a new report, even marking it completed, when the replacement
details could not be read.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l17` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:4838`.

Source only. crates/farhelm-supervisor/src/direct_agent/acp.rs:1292-1306,1338-1358 records non-null fields of the wrong
type as None plus a shared malformed flag. At 4808-4847 the retained action is invalidated correctly by note_report
(4915-4923), but the new drawer uses the old base for every None, including a supplied unreadable body or invalid
location. A new title and completion can thus be paired with the previous diff.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1257-1281,1302-1316,2468-2494 renders those parts together.
R-2G0T3 CONTRACT.md:1224-1226 says an unreadable field never counts as left out. Keep field-specific parse status so
only absent or null fields inherit. Compare acp/tests.rs:8509-8525 with a repeat carrying malformed replacement content
instead of no content.

Suggested bucket: other for inaccurate history. Later permission requests already refuse unknown actions.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
