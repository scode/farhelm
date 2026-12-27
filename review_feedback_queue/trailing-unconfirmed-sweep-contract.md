# Store rule calls every unconfirmed sweep a settled failure even when the host may still run

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

Following this rule could make a retry return a permanent failure when it should reconcile a potentially live session.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/f5` at `crates/farhelm-supervisor/src/store/CONTRACT.md:499–500`.

R-C927G says the session is kept as failed whenever process cleanup cannot be confirmed. When the sweep and host end
both fail, service/core.rs:13155–13165 keeps Launching with Pending, as R-DS43B lines 487–490 requires and
service/core/tests/failed_creates.rs:1638–1683 checks. Qualify the first sentence by confirmed host end and successful
settlement, preserving no refusal proof in either case. Also qualify retention on the session still existing.
service/core.rs:12980–13041 reports the unconfirmed cleanup but cannot retain anything after losing to Delete (R-A2RY0).

Suggested bucket: other, contradictory contract

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none
