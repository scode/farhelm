# The mode warning summary would warn on a supported legacy success that confirms the mode

Reviewed commit: b2bb295ce6f91b8c348b1a6cff4de8fcc05a3beb

## TLDR

Following the summary would tell users the mode is uncertain even when a restored agent request succeeded under the
older protocol.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/f2` at `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:661`.

Source comparison. R-A6JEC summary at crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:660-662 says “Warn when any
setting answer, the user's own included, reports another value or omits the requested choice, or, for the user's own
mode change, does not say which mode is active.” Detail 1383-1385 says “a bare success” for session/set_config_option
needs a warning but a “`session/set_mode` request saved by an earlier supervisor is confirmed by any success.”
R-3CZP5:1607 confirms that exception. A restored legacy user change answered with empty success reverses this decision.
Qualify the summary with the legacy exception.

Suggested bucket: other, spec maintenance.

Confidence: confirmed by contract comparison.

Possible cover: R-3CZP5 notes the exception only in detail.

Proposed drop: none
