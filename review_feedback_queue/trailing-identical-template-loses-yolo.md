# Applying an identical template drops a waiting YOLO question while another launch is pending

Reviewed commit: 06452fca3f8465d7b8ee5b34f042f150164aaccd

## TLDR

Reapplying the same template can make the permission question disappear. The user must launch again to get it back.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `menus-1/l7` at `crates/gui/farhelm-gui/src/launcher/view.rs:1220`.

Source only under crates/gui/farhelm-gui/src. Let a New command launch wait behind a permission notice, start a Clone
and reopen New from the notice while Clone is pending. launcher/replace_with_tests.rs:1635-1675,1685-1704 establish
concurrent template editing and question reopening. Apply a template matching the current command as in
launcher/search_view_tests.rs:2372-2422,2467-2479. launcher/view.rs:1217-1223 compares a request before and after
applying the batch. :1627-1639 returns None because :1400-1402 refuses any other pending launch. Thus :1256-1259 cannot
keep the question and :1132-1135 clears it even with identical content. Compare the launch payload independently of
temporary slot availability while keeping the actual submission gate and invalidating changed requests.

Suggested bucket: other, redundant resubmission and question.

Confidence: confirmed by source.

Possible cover: R-Y78T9 and R-S5F31 allow editing and block submission. Neither requires losing this question.

Proposed drop: none.
