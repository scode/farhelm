# The real scope test can lose its daemon to hangup before setsid

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

Likely, based on source inspection. The cleanup test can fail before reaching the Delete it is supposed to check.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l7` at `crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs:1760`.

Lines 1753–1765 report the background PID in the parent, so nothing orders setsid before host shutdown. A delayed child
still in the terminal foreground group can get SIGHUP before detaching (crates/terminal-host/SPEC.md, Ending),
invalidating 1775–1779. Report from inside the new session and wait for that report as the EndsAgent case does in the
same file.

Suggested bucket: other, test reliability only

Confidence: likely by source, depends on scheduling and inherited hangup disposition, no observed failure

Possible cover: none

Proposed drop: none
