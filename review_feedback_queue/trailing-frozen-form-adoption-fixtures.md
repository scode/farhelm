# Seven frozen format 8 adoption fixtures were overwritten when forms became enabled

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Upgrade checks no longer cover the original examples of running format 8 sessions that were never offered forms.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/l1` at `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:818`.

R-AE47K in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:816-819 and the v8 claim at :570 explicitly forbid
regeneration. Compare the seven blob IDs under crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v8 in
the parent against HEAD (after-gap, clear-configuring, clear-opening, fallback, mid-turn, pending, switched). The commit
describes rewriting for the new offer because no release had written v8. That exception is absent from the rule.
Rechecked at range end. Each replacement adds the forms_offered mark set to true. checkpoint/tests.rs:1071 consumes only
the replacement examples under those names, even after format 9. Restore the original bytes alongside the replacements,
with distinct names and adoption assertions including behavior without an offer.

Suggested bucket: other, coverage and contract issue only. No failed adoption established.

Confidence: confirmed by source and git metadata.

Possible cover: commit rationale about unreleased format, no exception in R-AE47K.

Proposed drop: none.
