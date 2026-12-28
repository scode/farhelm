# Confirming a centered Delete after its row disappears from a partial listing bypasses the deleting-host refusal

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

When a sandbox starts deleting while a second question is open, confirming can send another Delete instead of explaining
why it cannot start.

## Details

### Source from `bulk-actions/l16`

Change under review: 0f6965c3bcaa4a7c47a3c75075901f68a5ff38cc (#6313 incomplete fix, key-only check predates it).

Location: `crates/gui/farhelm-gui/src/session_list/environment_delete.rs:227-237`

Resolved through the follow-up question. Under crates/gui/farhelm-gui/src/, session_list/environment_delete.rs:317-329,
delete.rs:245-269 reopen a whole Delete after an unasked reply. Scroll the list while awaiting that reply (wheel does
not count as moving on, lifecycle_tests.rs:1991-1995). A listed row out of view gets a centered question without an
anchor (session_list.rs:852-859, session_list/menu.rs:666-692). A subsequent unavailable or truncated listing omitting
the row leaves the question open (session.rs:305-345). Let Hosts report Deleting during this interval, e.g. another
operator's removal. Confirm dispatches the frozen Delete (session_list/delete.rs:385-397). Despite the captured host,
session_list/environment_delete.rs:227-265 relies on environment.rs:259-266,285-294 which needs the missing SessionRow
even to inspect the host. operations.rs:1157-1169 checks retirement and key occupancy, not host state. Thus an otherwise
free key sends, contrary to session_list/CONTRACT.md:417-423 R-08Z5Q and the explicit no-send expectation at
environment_delete_tests.rs:764-809 which keeps the row present. Check the captured host directly and retain its reason
on the session key. The helm checks ownership and locking (crates/farhelm-helm/src/sessions/sandbox.rs:565-590 and
hosts.rs:1934-1957), so the finding is the extra dispatch and missed explanation, not successful concurrent removal.

Suggested bucket: other, feedback and redundant request within confirmed scope. Confidence: confirmed from source, no
runtime observation.

Possible cover: none.

Proposed drop: none.
