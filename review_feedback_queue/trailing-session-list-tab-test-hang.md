# A Tab regression can hang three session-list tests indefinitely

Reviewed commit: fe504f56c94e04fedd429c15c7c6de336fc5fcb7

## TLDR

If Tab stops moving between answers, the scroll tests can run forever instead of reporting where focus got stuck.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `keys-1/l5` at `crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs:2022`.

Confirmed at head by source. crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs:2021-2030 walks without a bound.
A swallowed Tab leaves prompt-cancel focused, satisfying the prefix assertion every time and never satisfying the loop
exit. The callers at 1920, 2050 and 2088 cannot reach their visibility assertions in that case. Check by tracing
unchanged focus through the condition. Bound traversal by the number of answers or fail on a repeated ID.

Suggested bucket: other, test tooling only.

Confidence: confirmed for the stated regression, no observed hang.

Possible cover: none

Proposed drop: none
