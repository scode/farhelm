# Settings link tests drain billed commands before checking that the press sent none

Reviewed commit: f3b5e56ca76f917209ce712e063a0ae27a4019c9

## TLDR

Tests meant to protect users from unintended billing can overlook a create or build sent when opening Settings.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `settings-1/l7` at `crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs:1472`.

In crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs:1471-1472 the new refusal test clicks the link and answers
everything with a keep predicate of |_| false. environment_launch_tests.rs:213-220,243-272 drains commands and answers
even unknown POSTs with 200. The later environment_creates check only sees subsequent requests. The changed setup-button
test in recipe_build_tests.rs:462-487 similarly drains both the open and close before billed checks the empty queue. An
extra request without a visible effect escapes both. Assert allowed reads and probes during each drain, using the
predicate at recipe_build_tests.rs:136-139 to fail on any other mutation.

Suggested bucket: other, gap in test coverage. No billed action found in production.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
