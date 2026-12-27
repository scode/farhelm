# Send can report leaving an open chat

Reviewed commit: 4bf393c9e39aa2d8d7bb916d33008e971e5d7f50

## TLDR

If a chat slips out of the session list while you record, pressing Send can report that you switched away and leave the
recording out of the draft.

## Details

Later fix keeps the automatic cutoff locally even when the row is missing. The ordinary explicit Send can still
misclassify a mounted chat as left. R-ZA9CQ covers missed deletion under filtering only. See
`CONTRACT/voice-dictation.md` (Summary), `crates/gui/farhelm-gui/src/voice/controller.rs` (event).

### Evidence at the reviewed revision

Later fix keeps the automatic cutoff locally even when the row is missing. The ordinary explicit Send can still
misclassify a mounted chat as left. R-ZA9CQ covers missed deletion under filtering only. See
`CONTRACT/voice-dictation.md` (Summary), `crates/gui/farhelm-gui/src/voice/controller.rs` (event).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/l17` at `crates/gui/farhelm-gui/src/voice/controller.rs:1211-1214`.

Commit `4bf393c9e39aa2d8d7bb916d33008e971e5d7f50` (unattended delivery on top of
184406a42e4f68bcf4e44d484be29855c9f8370c's missing-surface classification)

Begin dictation in the oldest of 500 sessions. Another session added on the same host pushes it outside the list
(crates/farhelm-helm/src/ui_channel/CONTRACT.md:295-303). Under crates/gui/farhelm-gui/src,
session_list/selection.rs:140-147,169-174 keeps the selection. session_pane/unavailable.rs:130-137 and
session_pane.rs:593-615,657-664 leave the set live. voice/controller.rs:371-378,1049-1057 does not treat a missing row
as stale. But :163-172 yields the same surface with no Agent and :1211-1214,1236-1239 calls it a switch. An explicit
Send then bypasses the visible chat via :947-953 and voice/recordings.rs:347-366,691-692. Even on successful upload the
chip never arrives and voice/files.rs:134-136 blames a switch. R-27FD6 requires attaching on the same live visible chat.
Separate the captured chat's entity and session identity from listing membership at completion, without relaxing
terminal status checks. Check an ongoing take crossing the host cap, not opening an already filtered session as in
speech-2/l11.

Suggested bucket: other, wrong delivery disposition and reason, speech retained.

Confidence: confirmed by source for a cap crossing, no execution.

Possible cover: R-ZA9CQ accepts missed external deletion under a filter, not a still-live chat being treated as left.

Proposed drop: none

Discovery: Confirmed terminal/set.rs:1650-1662 returns before follow_main_kind on an omitted row, so the existing chat
is not replaced by a grid. session_pane/card.rs:120-131 and retired.rs:39-48 leave it mounted.
crates/farhelm-helm/src/sessions.rs:759-774,5833-5861 resolves the full key and permits missing cache data. Even without
successful transfer, an automatic ten-minute finish in this same state goes straight to keep with Stopped::Switched
(controller.rs:947-955) because its intent is Record. That misses both automatic dispatch and notice despite the
unchanged live chat.
