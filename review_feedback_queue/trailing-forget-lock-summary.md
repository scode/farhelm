# Forget’s lock summary omits recipe exclusion and teardown requirements

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

A change following the summary could forget a host while recipe cleanup is in progress.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/f7` at `crates/farhelm-helm/src/environment/INTERNALS.md:120-123`.

R-6MRBP lines 120-123 list host locks, claim publication, machine and transactional checks, none of which require
checking recipe work in progress. Removing both calls to refuse_recipe_work in environment/forget_host.rs would satisfy
the summary but fail the explicit busy refusal at INTERNALS.md:541 and work_in_progress_refuses_a_forget_at_once. The
detail at 542-546 also requires retiring groups, tearing down each deleted ID and retiring routes after shared locks are
released. Include those obligations and the busy refusal in the summary. This is independent of the narrower scheduling
window in l1.

Suggested bucket: other, specification routing and review.

Confidence: confirmed by source and .agents/spec-compliance-review.md.

Possible cover: none

Proposed drop: none
