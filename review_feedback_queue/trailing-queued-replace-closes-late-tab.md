# Bulk Replace can end a tab opened after confirmation while queued behind another session

Reviewed commit: 4270f75cf0b99193a0d559a0186ac66bf901386e

## TLDR

Likely, based on source inspection. When a session already has a tab, a queued Replace can close a second shell that
opened and appeared in the list after the user confirmed.

## Details

R-7KJS4 names the pre-click window and uncounted tabs. Its detail might extend later but the rationale requires a
question holding the keyboard, unlike a post-answer queue. R-9BG71 does not settle future-tab scope for a numbered
warning. Treat as open. See `CONTRACT/destructive-consent.md` (R-7KJS4 summary), `CONTRACT/destructive-consent.md`
(R-7KJS4), `CONTRACT/destructive-consent.md` (R-9BG71).

### Evidence at the reviewed revision

R-7KJS4 names the pre-click window and uncounted tabs. Its detail might extend later but the rationale requires a
question holding the keyboard, unlike a post-answer queue. R-9BG71 does not settle future-tab scope for a numbered
warning. Treat as open. See `CONTRACT/destructive-consent.md` (R-7KJS4 summary), `CONTRACT/destructive-consent.md`
(R-7KJS4), `CONTRACT/destructive-consent.md` (R-9BG71).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/f2` at `crates/gui/farhelm-gui/src/session_list/bulk.rs:557`.

The independent assessment disagrees with the earlier conditional drop. The warning counts existing tabs
(crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs:322-327). For an exited agent with one tab at confirmation,
adding a second leaves AgentEnded unchanged.
crates/gui/farhelm-gui/src/session_list/bulk.rs:418-432,547-564,679-691,1439-1464 and
crates/farhelm-proto/src/lib.rs:1571-1584,3562-3569,3628-3634 compare the action and guard without retaining the
confirmed tab identities. See also session_list/bulk_start_tests.rs:571-584. The held session blocks a new local open
(crates/gui/farhelm-gui/src/terminal/set.rs:2770-2803), but an earlier timed-out open can finish after confirmation
while another request occupies the host (crates/farhelm-helm/src/sessions.rs:5751-5764).
crates/farhelm-supervisor/src/service/core.rs:15847-15866 permits that open beside an exited agent's final screen and
:15257-15262 does not exclude tabs under AgentEnded. The later contract clarification covers an unlisted tab. The
unresolved case is a tab both opened and listed after the answer, before dispatch. Retain the admitted tab identities
and refuse dispatch on a newly listed tab.

Suggested bucket: highest, the additional shell and its programs can be ended.

Confidence: likely from source and contract analysis only. The timing requires the earlier open to complete and be
listed during the queue wait. The new shell may have no user work yet. No runtime observation.

Possible cover: Pinned CONTRACT/destructive-consent.md R-7KJS4 and spec-lore/HISTORY.md:964-967 identify tabs opened
before the click. R-9BG71 covers explicit all-tabs warnings and R-MVW5B requires each row to describe which tabs Replace
closes. The consultation cites current CONTRACT/destructive-consent.md:35-39,222-233 and spec-lore/HISTORY.md:357-359
for the additional exception concerning a tab too new to be listed, based on keyboard capture and readiness. Neither
version explicitly accepts the post-answer listed tab.

Proposed drop: none
