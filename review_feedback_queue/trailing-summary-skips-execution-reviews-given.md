# Summary skips execution reviews when given a plan record directory alongside a round

Reviewed commit: f7432353c81b7afbd88c7230995b2f60d864a3d2

## TLDR

A combined plan and round cost report can silently exclude all the execution reviewers and still report zero missing
measurements.

## Details

Review tooling-1/l5 at f7432353c81b7afbd88c7230995b2f60d864a3d2

The summary invocation at .agents/spec-review-measurement.md:73-76 takes plan and round directories. Execution records
live under the plan’s notes/ while round measurements are top-level (:18-20, .agents/agent-records.md:26-29). Trace
those paths through scripts/spec-review-cost.ts:255-265. Only immediate regular files are selected. A round row
satisfies :279, and :235-238 and :284-292 count only selected rows. Passing notes/ directly works. Include the
designated plan notes directory when scanning plan roots, or diagnose the omitted directory explicitly. Cover mixed plan
and round roots alongside the flat planning test at :454-476. Static evidence only.

Suggested bucket: other, incomplete internal cost reports. Confidence: confirmed for the documented record roots.

Possible coverage: none
