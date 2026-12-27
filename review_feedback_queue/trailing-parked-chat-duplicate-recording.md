# Opening a filtered-out parked chat can show the same recording twice with inert Send and Continue buttons

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

Open session can show an interrupted recording in both the banner and the chat. Send and Continue appear available but
do nothing until the session list catches up.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/l11` at `crates/gui/farhelm-gui/src/voice/controller.rs:107-115`.

Corrected premise. A failed refresh alone preserves existing rows (crates/farhelm-helm/src/ui_channel.rs:496-503). Under
crates/gui/farhelm-gui/src, take a live direct chat with submitted work still pending (direct_agent/view.rs:2766-2768)
and a waiting recording. Leave for another session and filter the chat out. session_pane.rs:369-373,725-742 keeps its
set parked. Click voice/notice.rs:252-255 Open session. session_list/selection.rs:257-261,364-369 allows selection
before the query naming the chat returns. A failed query can prolong that gap. session_pane/unavailable.rs:130-137 needs
a stale row, so session_pane.rs:584-590,403-406,1174-1177 immediately draws the parked chat.
direct_agent/view.rs:10210-10212,10249-10254 still draws the bar and :5697-5713 checks only the live view and slots.
With free slots and no other capture voice/overlay.rs:529-538 enables the controls. But voice/controller.rs:163-172
lacks the row to supply an agent, so :107-115 cannot report the bar, voice/notice.rs:360-394 retains a second notice and
controller.rs:731-736,774-778,805-813 cannot reopen or deliver. Check before the named query completes. R-3J7J9 makes
the notice a substitute when status is hidden. Determine bar visibility from the mounted view independently of row
availability, and align button eligibility with actual action requirements.

Suggested bucket: other, duplicate UI and temporarily ineffective actions. Recording survives.

Confidence: confirmed by source for this ordering, no execution.

Possible cover: none

Proposed drop: none Additional checks: session_pane.rs:744-769 keeps the set while direct_agent/view.rs:2742-2768 names
unsent work, so the route need not rely on timing of a pending prompt reply. voice/overlay.rs:580-612 uses those
eligibility results for both buttons on a non-full take. The gap can also last beyond the reply if a now older session
falls outside its host's cap (session_list/selection.rs:127-147 retains selection on selected_cut or truncation).
