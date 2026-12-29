# A delayed Rename reply can remove a newer warning and briefly return the shield to green

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

The session list can show an older restricted setting after it has already shown broader access pending or observed.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review protocol/l3 at `crates/farhelm-helm/src/sessions.rs:4531`.

Synthesis adds caller and impact evidence. crates/farhelm-helm/src/client.rs:2389-2392,3179-3197 dispatches replies to
independent awaiting tasks. Even FIFO replies can be recorded out of order. The Rename seed at manager.rs:3204-3234 can
also invalidate a correcting refresh already in flight (:7764) without requesting another for definite status. A
subsequent successful list restores the warning. CONTRACT/session-status-row.md:382-388,440-445 and
crates/gui/farhelm-gui/src/session_list/row_marks.rs:369-384 show the consequence is the shield and its description. The
approved prompt path is dormant (crates/farhelm-helm/src/agent_requests.rs:311,349). Source confirms the reverse
ordering of the new merge. An agent Rename (crates/farhelm-helm/src/agent_requests.rs:596) runs independently of the
user's permission change. crates/farhelm-supervisor/src/service/handlers.rs:2987-3012,516-520 snapshots evidence
(service/status.rs:783) before awaiting metadata and sending. An older restricted reply can be recorded after a newer
warning from the permission route (crates/farhelm-helm/src/sessions.rs:3562-3569) or a listing. Rename replaces the row
at sessions.rs:4531. store.rs:11646-11661 and manager.rs:3152-3173 both use session_cache.rs:192-202, preserving status
and activity but no warning fields. crates/gui/farhelm-gui/src/permission.rs:150-162 then trusts the old summary on a
connected row. Preserve current permission evidence on Rename or compare per-run evidence revisions. Check both caches
for reversed mutation order. sessions_tests.rs:4020-4022 only exercises a stale listing and tab edit.

Reviewer priority — other, transient incorrect display until refresh. It changes no actual permissions. Confidence:
confirmed by source, no execution.

Possible overlap — R-QJB3P, R-X3YRS, R-P951M require current evidence and a run-long warning. R-86HKJ describes storing
Rename but does not accept regression.
