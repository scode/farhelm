# The unsaved undo promise of reopening the session fails on a retry after ambiguous cleanup

Reviewed commit: 6cdee328d7356ed4797693dd1eeefcfc27f7f49b

## TLDR

After two different Restart failures in the same supervisor the user may still have to restart successfully to open the
chat, although the global rule promises it can be opened immediately.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `restart-1/l6` at `CONTRACT/global.md:263–267`.

Resolved by checking the no-runtime retry. Under crates/farhelm-supervisor/src,
service/core/tests/direct_agents.rs:10714–10746 exercises two ambiguous failures with a readable old host and no runtime
between attempts. Instead consider the second start failing definitively and the store refusing abort_relaunch
(service/core/direct_agents.rs:4458–4469). The retry has read the history at 3881–3886, but 4248–4262 passes only
old.as_ref().map(...socket), hence None. Lines 4590–4595,4623–4637 explicitly publish no runtime. R-BQ832 qualifies
reopening with “if the session had one” whereas R-DCCV6 promises “can still be opened while that supervisor runs”.
spec-lore/HISTORY.md:456–461 accepts the subsequent supervisor restart limit, which has not occurred here. Clarify
whether reopening requires an existing runtime and align the two rules or retain a readable view from the settled host.
The test at 11157 starts with an installed runtime.

Suggested bucket: other, a contract discrepancy on an already unavailable session. History remains recoverable.

Confidence: confirmed by source only.

Possible cover: R-BQ832 qualifies the promise but gives no explicit acceptance rationale for this case.

Proposed drop: none
