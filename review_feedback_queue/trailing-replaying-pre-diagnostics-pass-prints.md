# Replaying a pre-diagnostics pass prints compaction counts absent from its saved summary

Reviewed commit: 1da014ca773fa5cda2b35845bb620ab3984519b5

## TLDR

When a maintainer resumes an older round, the recorder can report that it measured rereading for a pass whose saved
summary still says it did not.

## Details

Review tooling-1/f1 at 1da014ca773fa5cda2b35845bb620ab3984519b5

scripts/spec-review-cost.ts:203-220 remeasures on replay and explicitly accepts the saved v1 record without trace. It
preserves that record but prints stats(rows) from the fresh measurement. At :232-249 and :269-292 the summary uses only
persisted traces. Compare the pre-trace branch at :216 with .agents/spec-review-measurement.md under Reading the
results. Report stats on the accepted saved rows instead. The replay test at :455-475 uses unknown IDs with no trace and
checks file counts only. The mixed-cohort test at :418-452 checks summary arithmetic without replay.

Suggested bucket: other, inconsistent maintainer diagnostics only. Confidence: confirmed statically for a replay
matching the compatibility branch.

Possible coverage: none
