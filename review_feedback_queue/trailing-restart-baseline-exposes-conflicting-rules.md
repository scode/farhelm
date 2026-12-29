# Restart baseline exposes conflicting rules on when to publish the first dated working sample

Reviewed commit: 88294d2c7d89e7889b108f35f607415c9663df54

## TLDR

The row can still show an old activity time after Farhelm recognizes new work on consecutive samples.

## Details

Review lifecycle-7/l10 at 88294d2c7d89e7889b108f35f607415c9663df54 (later contract and publication change on
e026edce81ed4784e44ffdc3179937b92279b7f0).

Under crates/farhelm-supervisor/src/service, core.rs:3974,15737-15746 starts a fresh settling terminal.
ticker.rs:593-602 resets transition history. A spinner title in ../agent_kind/screen_reader.rs:1210-1216 can give
recognized Working on the first and next sample without any input. ticker.rs:855-870 clears settling but :290-298
correctly dates nothing without a prior sample (status/CONTRACT.md:502-508 R-MENA7). The next recognized Working sample
dates activity, but has neither a status nor flag change, no new burst (:310-324) and no input. Only input arms
publish_next_activity (:750-757), so :1877-1880,1904-1910 hold the first date until a later transition or flush
(:2136-2167). This conflicts with R-RRR6Z detail at status/CONTRACT.md:516-521, “The first activity after a Restart's
settling publishes as well.” Resolve the contract mismatch. If the broader promise stands, arm publication when
recognized work ends settling on an undated baseline. Compare :5005-5033 which seeds two samples before recognizing
work, skipping this boundary.

Suggested bucket: other, transient stale age. Confidence: confirmed by source, no timing observed.

Possible coverage: R-RRR6Z summary :97-100 specifically mentions input, narrower than the detail. R-MENA7 applies only
to the first sample. Correction after checking status/INTERNALS.md:103-110 R-3YG7J. It specifies input and same-sample
hints, then says “Everything else, the steady drift of a session that keeps working, waits for the flush.”
Implementation follows that narrower rule. The inconsistency is confirmed, but whether to change runtime behavior or
narrow R-RRR6Z detail needs a product interpretation.
