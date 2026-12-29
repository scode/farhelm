# Restoring /clear can leave an old returned-message note beside a new draft

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

After clearing a chat the editor can still say an earlier message was put back, even after the user has replaced it with
their next message.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l13 at `crates/gui/farhelm-gui/src/direct_agent/view.rs:7253`.

Resolved by tracing the independent note lifetime under crates/gui/farhelm-gui/src/direct_agent. CONTRACT.md:299-308
(R-A70GF) retires the put-back note on clear dispatch even with chips. Outside history a single edit replacing returned
text with /clear keeps that note (view.rs:2729-2739,14497-14509). Ordinary clear runs HistoryExit::Clear at 7133-7142.
Restore instead starts a hold at 7253-7256, and outbox.rs:362-375 changes held/ready messages only. Replace the command
with nonempty next text before a matching receipt. Even with no snapshot, view.rs:7323-7340 skips HistoryExit::Clear
because the draft differs, so 2747-2759 never retires the old editor claim. Retire just that claim at dispatch,
preserving the other counts and leaving draft consumption conditional. Check the dispatch and receipt separately with a
nonempty edit and chips. Revision after tracing admission and rendering. tests.rs:4840-4865 establishes the returned
prompt with a chip and a single replacement edit, but exercises only ordinary NewConversation.
view.rs:7507-7539,5532-5538 and outbox.rs:137-139 do not count a returned message as sending.
view.rs:12668-12685,12756-12771 still selects that Editor entry and displays UNSENT_TEXT. A successful receipt before
any new snapshot suffices.

Reviewer priority — other, stale diagnostic with no loss of text. Confidence: confirmed by source inspection only.
Revision after checking sibling causes. approval-ui/l15 needs a closed editor, which retires this note at
view.rs:3994-3999. approval-ui/l9 concerns action_notes.rs:152-189, independent of the outbox. model/l7 checks strip
dispatch at view/settings_menu.rs:663-671 where there is no restoring Clear. No overlap.

Possible overlap — l6 concerns an unchanged picked command. Here the edit is intentional and must survive.
