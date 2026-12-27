# A clamp that reveals all unread rows during work inspection can leave the pill counting them

Reviewed commit: b359d2984b8e09a5a88ee5123555a6b15c63d660

## TLDR

When closing a large inner drawer lets the entire conversation fit again, the new-lines button can still cover the
output it points to.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-2/l3` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:9469`.

Source trace resolves the lead. In crates/gui/farhelm-gui/src/direct_agent/view.rs:9408-9417,9467-9474, a reader with
work open and unread lines below the viewport starts a frame above the old bottom. Folding an inner drawer while keeping
work open can make everything fit. That frame builds the pill (:9993-10023) and sets unsettled to None. After layout
clamps to bottom (:10041-10057), neither seen_end nor the pill is reconciled because :10053-10068 only runs for a frame
starting at bottom. Additional check: view.rs:9928-9932 gets no automatic second frame from geometry.rs:469-471 at
unchanged room, and :10070 only requests one for table width changes. A later unrelated frame may correct it, but if the
next frame also overflows with new output the old count carries over. Check
tests/work.rs::output_in_sight_below_open_work_is_not_new with overflow first and an inner collapse at constant width.
Compare actual bottom after layout whenever there are unread rows and schedule a redraw when pill visibility differs,
leaving inspection active.

Suggested bucket: other, temporary miscount and obstruction.

Confidence: confirmed for the clamp frame by source, duration depends on unrelated redraws.

Possible cover: R-Q76YA

Proposed drop: none
