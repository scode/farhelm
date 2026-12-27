# Keyboard Restart/Replace from the marked menu skips the promised move to the marked count when no question opens

Reviewed commit: 4270f75cf0b99193a0d559a0186ac66bf901386e

## TLDR

Pressing Enter on Restart/Replace from the marked menu can put the keyboard back in the session instead of on the marked
count.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/l13` at `crates/gui/farhelm-gui/src/session_list/bulk.rs:1596`.

Commit `4270f75cf0b99193a0d559a0186ac66bf901386e` restates the keyboard contract but inherits the menu gap.

Under crates/gui/farhelm-gui/src/session_list, marking.rs:1153-1159,1185-1204 gives the lifecycle menu its own start
handle and returns to the opener. :1435-1441 closes it before bulk_start. bulk.rs:1596-1600 checks only the bar handle
(marking.rs:725), which the restored opener need not be. With focus in a terminal, right-click two marked ended rows'
selection as in context_menu_tests.rs:420-433 and press Enter on the first item. Compare bulk_start_tests.rs:440 (bar)
and :701 (confirmed batch). Pass keyboard activation from the menu explicitly and focus the count on unasked keyboard
starts while preserving pointer behavior.

Suggested bucket: other, keyboard focus mismatch.

Confidence: confirmed by source only.

Possible cover: CONTRACT/session-list.md:103-104 R-E517W and R-3VDST. prompt/CONTRACT.md:406-408 covers dismissal of a
question, not this unasked route. Additional verification: layers.rs:1735-1770 restores bottom.opener, and
CONTRACT/session-list.md:680-686 says “each acting as the bar's control does”. Shift+F10 from a marked row followed by
Enter is the keyboard-only case. bulk_start_tests.rs:437 uses a pointer click on the bar, so its focus assertion misses
the menu.

Proposed drop: none
