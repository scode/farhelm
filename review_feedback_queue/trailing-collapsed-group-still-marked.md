# Bulk Delete can retain a just-collapsed group's marks until redraw

Reviewed commit: 67e8869c9edc3eddd99c493bf1c82e91d66a0e25

## TLDR

Collapse a group immediately before bulk Delete and its marked sessions can still be deleted, even without a question.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `menus-1/l2` at `crates/gui/farhelm-gui/src/session_list/bulk.rs:1150`.

Commit `67e8869c9edc3eddd99c493bf1c82e91d66a0e25` (incomplete fix, pre-existing behavior).

Source only. session_list/groups.rs:163-185 queues the new collapse immediately. session_list.rs:912-950 and
groups.rs:798-834 apply collapse locally after reading the served order, without clearing marks. bulk.rs:1150-1165
intersects the prior projection only with that uncollapsed order and Hosts/availability. At :1188, :1289 and :1550 a
same-frame press or answer therefore still admits collapsed members, including an ordinary session with Skip on and no
tabs. Compare the carried-row cases in bulk_tests.rs with a collapse instead of an order removal. Reuse the effective
group visibility projection, including queued changes and held layout, as a veto at admission. R-RBXFM, R-PTEYX,
R-G7ACS. Synthesis clarification: session_list/groups.rs:250-275 routes an enabled header toggle straight to
toggle_group. The local case is the initial bulk press, not a toggle behind a modal question. For Confirm, the analogous
case would require pushed collapse metadata before redraw. A collapse on another client does not itself prove a local
withdrawal. The strongest case is a local collapse followed by a Skip-enabled initial Delete. This is a gap in the
current-visibility check, not a violation of the narrower promise to remove actual unmarks. The last painted frame still
contains the targets, so whether the contract requires the extra veto is less certain than the implementation behavior.

Suggested bucket: highest, a session can be removed.

Confidence: confirmed by source for the pre-redraw interval, interpretation of displayed at acceptance is uncertain.

Possible cover: R-5NHH8 and R-XRNS6 in CONTRACT/helm-connection.md allow some early input, but R-YT23K preserves named
guards. R-RBXFM specifies collapse.

Proposed drop: none.
