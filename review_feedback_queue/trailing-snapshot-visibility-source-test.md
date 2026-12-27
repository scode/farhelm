# Diagnostic snapshot test cannot detect a duplicated or swapped visibility source

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A regression hiding a stale window visibility value from maintainers would pass the new test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `window-1/l2` at `vendor/gpui/src/window.rs:9545`.

Source inspection resolves the lead. vendor/gpui/src/window.rs:9528-9554 intends to check independent values.
vendor/gpui/src/platform/test/window.rs:214-223 updates platform visibility and calls the observer synchronously. Both
assertions therefore expect identical pairs. Reading either source twice at window.rs:2963-2966 would satisfy all four
assertions. The implementation currently uses distinct sources. Set only the window's cached visibility in the module
test and assert unequal values before checking convergence.

Suggested bucket: other, diagnostic test only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
