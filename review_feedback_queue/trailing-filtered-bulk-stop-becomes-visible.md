# A filtered bulk Stop that becomes visible while pending can keep waiting forever after a pre-reply success

Reviewed commit: 921dafaf5322a482e1b9afc969d0e3c0d5065d58

## TLDR

If the user clears a filter during a bulk Stop, a completed Stop can still say it is waiting until another operation or
window reset.

## Details

Review messages-12/l2 at 921dafaf5322a482e1b9afc969d0e3c0d5065d58

Extended during synthesis to verify the event order on the real channel. In crates/gui/farhelm-gui/src/,
operations.rs:327-332,1079-1094,1350 captures no success number for a hidden Stop and sends it unordered.
crates/farhelm-helm/src/ui_channel.rs:1189-1198 handles a filter change while that Stop runs and flushes the list. Back
in GUI session_list.rs:597 and operations.rs:1785-1806 only failures are checked, so a first visible number of 4 goes
unrecorded. The channel flushes changes before the 504 (ui_channel.rs:1212-1213,1235-1251), so success 5 can already be
visible. operations.rs:1435-1442 passes None and session_list/outcome.rs:173-178 learns 5 as the baseline. No further
increase is due. Compare session_list/bulk_tests.rs:647-705 (row returns after timeout) with
session_list/lifecycle_tests.rs:1374-1393 (success before reply with known baseline). Check their combined order with
the row returning before success and before the reply. Learn missing baselines on dispatched in-flight operations too,
preserving known numbers.

Suggested bucket: other, narrow timing and misleading persistent status. Confidence: confirmed by source only.

Possible coverage: R-0AM7N requires the first observed number. R-FYHV7 allows success while the window lacked the row,
but here it returned before success.
