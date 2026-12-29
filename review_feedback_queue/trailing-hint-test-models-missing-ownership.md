# The hint test models missing ownership proof with an invalid Pi locator

Reviewed commit: 37a77aae3ea3f7aa40e42ca731ce79102f4e653a

## TLDR

The test can pass without exercising the unverified conversation it claims to cover.

## Details

Review launch-11/l3 at 37a77aae3ea3f7aa40e42ca731ce79102f4e653a

Resolved by checking the offer and admission rules. service/capture.rs:1634-1660 sets Pi, version zero and "historical".
agent_kind/mod.rs:2832-2836 excludes Pi from ownership proof (R-X4A5H). Lines 2672,2691-2698 reject the malformed
locator regardless of proof. service/capture.rs:435-442 would not mirror that value. The test does catch removal of a
reason-only hint but cannot detect a failure specific to a valid locator missing proof. Use a valid OMP file locator
with version zero and assert the same locator offers Resume with version one, or use a valid Pi locator without a file
and specify that case instead.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: none
