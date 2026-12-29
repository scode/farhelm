# Holding Dismiss across another Delete reply marks the later warning read as well

Reviewed commit: f6dacf0c2036f139e51377aeaf2dbdb88b34c0ad

## TLDR

Start dismissing a cleanup warning, and a second warning arriving during the same click can lose both its inline copy
and its unread status without a fresh press.

## Details

Review lifecycle-6/l3 at f6dacf0c2036f139e51377aeaf2dbdb88b34c0ad

Synthesis separates this from l1. At crates/gui/farhelm-gui/src/session_list/delete_notice.rs:285-299,310-330 the same
top-aligned Dismiss button survives another reply, with a new cutoff. A full band need not move.
vendor/gpui/src/elements/div.rs:3130-3154,3278-3307 keeps mouse down by element identity and uses the release frame’s
listener if hovered. components/mod.rs:559-568 passes that through. A release even seconds later after presentation
acknowledges both at delete_notice.rs:227-240. The later notice may have been displayed, unlike the original keyboard
concern. As in terminal/attachments.rs:452-470 a captured cutoff protects an old callback only. Unlike answering a leave
question this involves no frozen confirmation. Check which IDs reach marks for a press spanning a second presented
reply. Bind pointer activation to the press cutoff and connection or cancel on change. delete_notice_tests.rs:278-286
covers delivery before redraw only.

Suggested bucket: other, the history remains until cleared. Confidence: confirmed by source, no runtime observation.

Possible coverage: R-G9KB0, R-74JV4 and R-FN8KY. No explicit named down-time guard for this button. R-5NHH8 and R-XRNS6
concern early delivery before an update appears, not a press held across a fully presented update. The functional
concern is expanding the acknowledgement during a gesture.
