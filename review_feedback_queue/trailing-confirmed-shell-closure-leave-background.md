# Confirmed shell closure can leave background uploads running until a roster refresh

Reviewed commit: ac55bc0b7850c91bf83f3fb46c7b9c13a66f73c3

## TLDR

Files can keep uploading after their shell tab has closed, including files still queued. The interruption report may
never appear.

## Details

Review hosts-12/l3 at ac55bc0b7850c91bf83f3fb46c7b9c13a66f73c3

Source inspection at range end, under crates/gui/farhelm-gui/src/. terminal/set.rs:3547-3579 handles a successful close
only by updating the weak set, marking the tab closed and moving the selection. It does not interrupt the session-owned
queue. terminal/attached.rs:1399-1408 also leaves uploads alone on TabClosed. terminal/attachments.rs:1149-1171 requires
a row without the tab or proof the entire session is gone. After switching sessions with a filter excluding the old
session the set can be gone and no such row arrives. Discovery correction: withdraw the general ordering claim because
crates/farhelm-helm/src/ui_channel/CONTRACT.md R-6XCCZ orders collection changes before the reply. This does not supply
changes to a row excluded by a filter. The queue continues on detach and advances to the next file
(terminal/attachments.rs:1199-1210,1442ff), contrary to CONTRACT/attachments.md R-DYVZK. Verify by tracing a successful
close with the old row filtered out, contrasting terminal/set.rs:2156-2163 which handles actual roster removal. Capture
the full session and tab key in the operation and interrupt the active queue on confirmed close independently of the
set, also on definitive tab_closed. Keep handover idempotent. Synthesis clarification.
crates/farhelm-helm/src/sessions.rs:6803-6813 records removal before replying, but the response is an empty object and
does not deliver the row to this window. terminal/set/tests.rs:2733-2747 supplies the updated roster directly via
push_tabs, so it catches broken removal handling but cannot rule out the filtered case. The definitive detach code also
appears in terminal/attached.rs:882-900 for restoration only. The handover at :2346-2350 is for a UI session reset. The
filtered route needs no assumption about whether a successful response beats the push. The comment at
terminal/set.rs:3617-3620 specifically concerns refusals.

Suggested bucket: other, a timing-dependent extra transfer and misleading result with original files intact. Confidence:
confirmed by source. Discovery pass 2 adds a second route: crates/farhelm-helm/src/sessions.rs:1817-1832 tolerates
failed tab cache edits, so even an unfiltered window can retain the old roster, consistent with
terminal/set/tests.rs:808-835. This does not require the channel to reorder replies.

Possible coverage: hosts-9/l3 shares the close callback but concerns the view-owned clipboard read.
terminal/attached.rs:660-664 cancels a copy at release and detaches ordinary uploads to continue. Cancelling only the
copy or dropping the view will not stop the session-owned upload queue. Coordinate the callback fix but preserve
separate cancellation and notice obligations.
