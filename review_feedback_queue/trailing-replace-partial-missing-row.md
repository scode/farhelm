# Plain Replace hides the timely partial result when the original row disappears before the reply

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When the host removes the original but its answer is lost, the replacement can start without the user seeing what
happened.

## Details

Review report restart-1/l4 on 41764734d5526c08dfbc529aa11cd800114c9bd0 (updated the test to require silence on a marked
partial result, the production gap predates this change).

crates/farhelm-helm/src/sessions.rs:6758 and :6887 produce the unconfirmed result. In
crates/gui/farhelm-gui/src/session_list/replace.rs:660-681 only a YOLO refusal gets special handling. The ordinary line
is tied to the source. The changed test at session_list/lifecycle_tests.rs:2190-2215 supplies removal before the marked
reply, checks the selection changes and requires the message to be absent. No late notice covers timely replies
(CONTRACT/notifications-notices.md:503-508, R-W9SPS). R-FYHV7 permits a waiting line to disappear on removal, but
R-97RYH requires an outcome. Preserve selection release and use a window notice when no source remains. Verify the
existing assertion instead requires the fallback.

Suggested bucket: other, occasional missing feedback. Confidence: confirmed by source for this ordering.

Synthesis revision: cite the direct timely-reply rule. Distinct from warnings-1/l4, where operations.rs:1759-1785
overwrites a prior failure on a surviving row. Here no subsequent operation or skip is required. The source disappears
while Replace is pending and the first result has nowhere to display. Also check removal just after the reply before the
next paint.

Possible cover: test comment cites a parity deviation, no explicit acceptance in R-FYHV7.

Proposed drop: none
