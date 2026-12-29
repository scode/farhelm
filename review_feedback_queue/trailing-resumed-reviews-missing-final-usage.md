# Resumed reviews with missing final usage can silently charge only the earlier work

Reviewed commit: f7432353c81b7afbd88c7230995b2f60d864a3d2

## TLDR

A resumed reviewer can count as fully measured even when the final assignment’s token count is missing.

## Details

Review tooling-1/l2 at f7432353c81b7afbd88c7230995b2f60d864a3d2

.agents/spec-review-measurement.md ("Recording a pass") requires recording cross children after last use and reporting
missing final usage as a gap. In scripts/spec-review-cost.ts:90-104 a new Codex task resets complete but retains latest.
Completion without another matching usage record then satisfies :129-131 with earlier totals. Claude likewise retains
end_turn across a new user request with no reply (:108-126). Compare the last assignment boundary with the last evidence
of completion and usage. Invalidate stale completion on new work and require current usage, retaining cumulative
accounting when available. Existing single-task checks do not cover resumed incomplete logs.

Suggested bucket: other, maintainer measurement only. Confidence: confirmed by source for missing records, frequency
unknown. No execution.

Possible coverage: none
