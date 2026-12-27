# An unconfirmed direct host shutdown discards the child identity needed for the next Delete

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

If the host later exits, deleting the kept session can leave its agent running.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l6` at `crates/farhelm-supervisor/src/service/core.rs:13155`.

In crates/farhelm-supervisor/src/service/core.rs:13055–13063,17016–17026 the supervisor obtains child even for failed
host shutdown. Lines 13155–13165 pass None as leftover_child, and service/core/direct_agents.rs:1640–1647 closes the
direct runtime and returns no terminal. If the rollback sweep failed and the host later exits leaving its unmarked
child, Delete cannot obtain the child again from that host. service/teardown.rs uses the entry pin, which is now absent.
Compare R-KQHJK. service/core/tests/failed_creates.rs:1643–1686 models this combination but ends without inspecting the
pin or exercising Delete. Pass child into the retained launch for direct agents, as for an unconfirmed failed start.

Suggested bucket: high, cleanup can abandon a running process

Confidence: confirmed loss of pin by inspection, survivor depends on host exit and unscoped process

Possible cover: R-XJFA6 allows coinciding independent rare failures. R-KQHJK explicitly requires retaining a pin on
unconfirmed end, even before a survivor is established.

Proposed drop: none
