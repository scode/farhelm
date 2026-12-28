# The automatic read summary omits restored sessions that have never had a seen record

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the summary alone would mark a restored session read after its first automatic read failed, despite the full
rule saying it stays unread.

## Details

### Source from `notifications/f1`

Change under review: 6a816a403d2431800bee61bbdf49dbe09f7788a2

Location: `CONTRACT/session-status-row.md:138`

Source only. CONTRACT/session-status-row.md:138–145 exempts a session “marked unread” and points to R-91S3P, whose
detail at 717–723 discusses manual marks. R-S6QD9 at 651–655 also exempts never-marked sessions, absent from its summary
at 134–135. The distinction matters after a successful visit save but failed automatic mark (R-M47XV).
crates/gui/farhelm-gui/src/session_list/selection.rs:392–397 correctly checks for any absent record. Compare
spec-lore/HISTORY.md:22–26. State the no-record condition in R-G6GBH and R-S6QD9 summaries and make the scope clear in
R-91S3P.

Suggested bucket: other, specification mismatch only. Confidence: confirmed.

Possible cover: none

Proposed drop: none
