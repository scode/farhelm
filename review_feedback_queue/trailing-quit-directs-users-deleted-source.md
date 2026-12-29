# Quit directs users to a deleted source session for a waiting Clone or Replace draft

Reviewed commit: 8bf54d0e44da6fdbc9f56c8bf5325e2f91f6d35e

## TLDR

After dismissing a failed launch notice and deleting the original session, users can keep getting an exit warning whose
recovery instructions cannot retrieve their writing.

## Details

Review composer-3/l4 at 8bf54d0e44da6fdbc9f56c8bf5325e2f91f6d35e

Synthesis extends the Clone trace. session_list/menu.rs:1436 and session_pane/header.rs:881 are the production Clone
controls, both tied to the source. main_view.rs:759–768 is the only production open_behind caller and lives on the
launch banner. drafts.rs:1067–1096 concerns session-owned drafts, separate from retained launcher forms. Source only,
paths under crates/gui/farhelm-gui/src/. Trace a refused Clone after moving on. launcher/launch.rs:1705–1721 retains the
form. Dismissing its notice and removing the source does not remove it or restore that notice (276–281,1755–1769).
exit_loss at 365–372 still counts it. desktop/quit.rs:208–210 tells users to reopen New or use the original session.
launcher/entry.rs:171 only restores New, 262–270 and 319–327 require the original action and session key. The source row
no longer exists and open_behind at launcher/launch.rs:1776 needs a notice. Verify against the dismissed-notice path in
exit_loss_keeps_equal_drafts_on_different_forms with a removed source. Offer a way to recover the specific waiting
messages from New independent of source availability, or restore access to the notices on cancellation.

Suggested bucket: high. A dead end for potentially substantial writing. The route to losing access predates this warning
and it still warns before discarding. No new silent loss established. Confidence: confirmed by source for the listed
recovery routes.

Possible coverage: Cross-reference messages-13 on losing access after source deletion. This report concerns the exit
instructions for the independent Clone form, even when the deleted session itself has no draft. R-G2CDR restricts
same-action reopening to available actions but does not exempt R-WP6AH recovery instructions.
