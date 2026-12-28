# A disconnected tab caller can leave a durable cache edit outside refresh ordering

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If the window disconnects as the helm records a tab change, the next window can briefly see an older tab list overwrite
the change.

## Details

### Source from `transport/l12`

Change under review: 2688572d19c079424d9f015ffd1a82328eacd53c

Location: `crates/farhelm-helm/src/sessions.rs:5896`

crates/farhelm-helm/src/lib.rs:1023-1039 still assumes tabs have “no local follow-through”. The UI channel drops its
command futures on socket close (ui_channel.rs:1265-1273). Before timeout sessions.rs:4151-4165,5891-5906,5938-5948
polls the tab operation inline, now including manager.rs:2882-2900,2968-2972. Once store.rs:11143-11155,11263 submits
the write through crates/farhelm-common/src/db.rs:325-339, cancelling the waiter releases the cache lock but the
blocking transaction still commits. Even cancellation after commit before the waiter resumes skips manager.rs:3058-3066
epoch advance and feed bump. A pre-edit drain waiting for that lock passes :7398-7429 and replaces the row, contrary to
R-CP674. A later hint can repair this but does not prevent the stale commit. Preserve cancellability while waiting for
the supervisor per R-TPNGF, then own the recording through lock release and notification. Update the registration
comment.

Suggested bucket: other, temporary inconsistency requiring disconnection during recording. Confidence: confirmed source
interleaving.

Possible cover: R-TD4PH allows failed recording, not an untracked committed write.

Proposed drop: none
