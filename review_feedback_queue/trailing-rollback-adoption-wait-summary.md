# The rollback summary allows skipping the adoption wait required before treating a host as unread

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

Someone following the short rule can abandon a still-starting agent that the full rule requires waiting for.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l15` at `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md:93–96`.

Refining the lead. The summary already implies preserving known pins by including surviving children. Its final no-root
clause, however, lets a reader skip the wait when a direct host has started but adoption is still connecting. The detail
at 365–368 requires waiting one attempt and treating failure to adopt a running host as unconfirmed. Compare
service/core/direct_agents.rs:1606–1634 and service/core/tests/failed_creates.rs:707–710. Name the wait and uncertainty
in the summary, qualifying the never-read case and pointing to the failed-start exceptions. The original change added
this distinction and later edits retained it.

Suggested bucket: other, spec summary could misdirect future changes

Confidence: confirmed by source inspection

Possible cover: R-TMNM3 requires confirmation but does not state the wait.

Proposed drop: none
