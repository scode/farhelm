# Bulk Delete still tells skipped siblings to wait and retry after the desktop says their environment no longer exists

Reviewed commit: 825588b1ec5f2cc3ecaeb81c896b0e4379d422b3

## TLDR

When a bulk Delete takes too long and the provider confirms the sandbox or container is gone, Farhelm clears the first
session’s progress but can still tell the user that deletion is running and to wait before retrying on the other
sessions.

## Details

Review environment-7/l7 at 825588b1ec5f2cc3ecaeb81c896b0e4379d422b3 (incomplete retirement of progress when absence
becomes known, the sibling text predates it)

Static source under crates/gui/farhelm-gui/src. A connected environment can have two marked sessions.
session_list/environment_delete.rs:341-365 returns true on 504 even if delete_settled already suppressed the first line.
session_list/bulk.rs:1784-1795,1868-1889 then sends queued rows through leave_line (:224-247). For a sibling without an
earlier notice, operations.rs:1573-1589,1501-1509 stores an ordinary danger line without a host. host_notices at
:1810-1817 never yields that line to session_list/environment.rs:990-1023. Consequently either arrival order leaves
stale instructions on a retained row (session_list/outcome.rs:135-138,193-208) beside the new missing cause
(session_list/status.rs:550-551). Compare the connected bulk case at session_list/bulk_tests.rs:3513-3578 with
environment_delete_tests.rs:1087-1132, which sends only a single Delete. Associate the skip reason with the environment
and retire its wait/retry instruction on confirmed absence, keeping the factual skipped outcome. Check both orders.
Validation extension: the first 504 can precede a disconnect because
crates/farhelm-helm/src/sessions/sandbox.rs:198-219,267-274,308-322 allows 60 seconds for a turn and 240 for a
supervisor answer. After the 20-second response the provider can remove the environment externally, leaving cached rows.
GUI session_list/row.rs:646-654 draws row_line independently of stale status. No need for a provider lookup to overlap
the request itself.

Suggested bucket: other, contradictory recovery guidance after a slow bulk operation. Confidence: confirmed by source
while cached siblings remain listed.

Possible coverage: R-V1F7P requires explaining the withheld requests, but does not require ongoing wait advice after the
environment is gone. Distinct from environment-5/l11 involving missing late reporting before whole-environment removal.
