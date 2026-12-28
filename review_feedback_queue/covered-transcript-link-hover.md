# Returning by keyboard to a covered transcript can hover a link behind an approval card

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A link under a card can regain its underline or destination display even though the pointer is over the card.

## Details

### Source from `messages/l15`

Change under review: a45bd8df723ed40035c4a5d140e5933bc84bb943

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:10146`

Confirmed a stale hit-state path. Paths under crates/gui/farhelm-gui/src. With the pointer on the transcript, typing and
a redraw now retain over (direct_agent/view.rs:10146-52). Switch by keyboard to a shell tab. terminal/set.rs:1688-99
calls direct_agent/view.rs:2613-28. direct_agent/links.rs:596-599 clears rows but leaves over true. When an approval
card now covers the location (approvals/region.rs:757), returning to chat mounts a fresh GPUI hover listener.
vendor/gpui/src/window.rs:1248-52 retains only accessed frame state and vendor/gpui/src/elements/div.rs:3311-39 defaults
to false, so the covered hit sends no leave. direct_agent/links.rs:851-61,1123-48 then reuses over and finds links by
text geometry alone (host_text.rs:1192-1219). This latent lifecycle gap now survives intervening typing. Check the
tab-return sequence with a card over a link, comparing the normal covered hover case in direct_agent/tests.rs:17650.
Reconcile over with the actual hit test on remount, including when no intermediate frame was drawn. No click or
activation inferred.

Suggested bucket: other, stale hover indication requiring specific switching and overlap.

Confidence: confirmed by source for a fresh remount behind an occluding control.

Possible cover: none

Proposed drop: none
