# Module summaries omit the new blocked-turn exception and the conditions for classifying it

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

Someone following the module summaries could add a redundant stop row after the hook warning or mislabel an ordinary
empty result.

## Details

R-F20D9 in crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:107–130 singles out supersession for no completion row
and describes normal empty turns. Only its detail at 995–997 excludes blocked turns. A generic exceptional stop line for
Blocked would satisfy the summary and violate the detail and R-P2FZ3 (CONTRACT/direct-agents.md:57). R-S4ME6 in
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:855–861 likewise says only that a matching root result ends the
prompt. Its detail at 3553–58 adds the zero-turn result gates and warning order. A matching successful result for a
local command must not get this warning. Add blocked to R-F20D9's exceptions and name hook detection, its special cases
and warning order in R-S4ME6's summary. The implementation already handles both cases at transcript.rs:4444 and
claude-v3.mjs:738–743.

Suggested bucket: other, specification maintenance only. Confidence: confirmed by source.

Possible cover: R-P2FZ3 states the user-visible outcome but the module summaries must stand on their own under
.agents/spec-compliance-review.md.

Introduced in f0acfd7bd74f65c141370fef691a5c2c45a4d585.

Trailing review claude/f2.
