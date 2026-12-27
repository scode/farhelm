# Clean rollback test never checks that the host ended

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

The test can miss an abandoned host even if all its checks pass.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/f1` at `crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs:658–680`.

Lines 658–660 explicitly require host death. assert_tree_ended at 478–493 checks only agent and child. host_starts at
470–476 just counts attempts. A regression that skips shutdown and reports success after sweeping both processes passes
the other database, profile and reply assertions. Record the host identity independently and verify it ended for both
kinds before teardown, as R-SCC4F requires.

Suggested bucket: other, test coverage

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none
