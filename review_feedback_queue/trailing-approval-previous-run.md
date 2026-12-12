# A new approval can display a previous run’s tool details

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

After Restart, an approval can show a command or diff from the previous run.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r18`, log line 90, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:498-509,658-664`

TLDR After Restart, a permission question can show the command or diff from the prior run while the answer authorizes
the new request.

Details: CONTRACT/sessions-restart.md R-TK73X:251-254 keeps the earlier transcript on resume.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:498-509 now identifies the new run but :658-664 still searches
through all earlier tools by ID. crates/farhelm-supervisor/src/direct_agent/acp.rs:1865-1889,1905-1918 accepts a
permission referencing a tool ID without inline content and emits no new tool record in that case. If the prior run had
that ID and no current tool record exists, GUI view.rs:2707-2727 renders the old details under the current title and
buttons.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 GUI transcript.rs:499-508,666-670, view.rs:2782-2857,1613-1651 and
supervisor acp.rs:1955-2008,2311-2349 still match. CONTRACT/direct-agents.md R-N40W8:147-150 requires “the exact
command, path or diff the agent asks about”. Limit approval details to this run, signal missing details rather than
borrow them, check a resumed run with an ID reused before its tool start.

Bucket highest for misleading authorization detail, confirmed consumer and accepted producer path by source only. No
assumption an installed agent actually reuses IDs or that any action ran. Existing lookup predates this change; the
changed run separation leaves this consumer out. Distinct from restore r5: no surviving rendered ask, option IDs reused,
or redraw race necessary.

possible_cover none. proposed_drop false. More precise source route at pinned tip: acp.rs:524-533 allows locations
independently of optional content. A request with current locations but absent content still takes :1999-2005 without
starting a new record, bypassing the location projection in :2114-2118. GUI transcript.rs:1147-1161 takes paths and body
from the matched older call, even if finished. Thus the detail can actively substitute a previous path for one the new
request supplied. The guard in view.rs:1632-1639 does not change this on a fully shown question. Preserve location-only
request data as well as scoping lookup. No claim of malicious behavior or action execution. Interface scope at pinned
tip: acp.rs:1999-2005 does not require the ID to be present in open_tools for this route. No earlier turn in this
process, missing checkpoint detail (restore/r19), or same-run reuse (send/s27) is required. A fresh driver and a resumed
transcript with the earlier call suffice. Restricting lookup to the current run addresses this case independently of
same-run updates and checkpoint retention. Comparison with send/s30: supervisor direct_agent/transcript.rs:85-95 passes
a normal short ID through unchanged. Reusing that same ID after Restart suffices for r18 even with an injective ID
mapping. Conversely a fix to scope by run would not address same-run aliasing between distinct keys. Restore/r27 is a
separate historical display path. GUI transcript.rs:272-285 seeds seen_asks with current pending requests before
reconstructing prior PermissionResolved entries at :456-471. The current ask comes from :297,660-663. Its tool lookup at
:666-670 is independent of seen_asks. Fixing the history labels alone therefore leaves r18 intact.
