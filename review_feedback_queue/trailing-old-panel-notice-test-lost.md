# The old-panel notice test lost its assertion at the start of the replacement transfer

Reviewed commit: 071c404dffc1761feb61c8402aeb8f42e9a8e8e7

## TLDR

A stale notice could say nothing was exported or imported throughout the new transfer without this test catching it.

## Details

Review settings-6/l1 at 071c404dffc1761feb61c8402aeb8f42e9a8e8e7

Revising the candidate because removing withdrawal entirely and delaying it are different regressions. The prior test
checked immediately after taking the new request. In crates/gui/farhelm-gui/src/settings/transfer_tests.rs:1654-1675 the
test still explicitly specifies removal on file selection. But finish_new_transfer (1599-1611) answers the new request,
cancels the import question where applicable, and closes Settings before the empty notice check. Compare the assertion
order with transfer.rs:612,740. Moving withdrawal to completion would satisfy this test. Check posted notices after
taking the fake request and before replying, and keep the final check if useful.

Suggested bucket: other. This is a regression in coverage. Current production code does withdraw at selection.
Confidence: confirmed by static comparison of assertion order.

Possible coverage: none.
