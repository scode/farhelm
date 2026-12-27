# The lost-to-Delete test accepts a generic scope error without identifying the scope

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

A regression could remove the only identifier for manual cleanup without failing the test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/f2` at `crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs:1693–1713`.

The test promises that the error names the scope after the row is gone. Line 1711 checks only for the substring scope.
Capture the fake manager’s unit or the created session ID before deletion and check for the full unit in the reply for
both launch kinds.

Suggested bucket: other, test coverage

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none
