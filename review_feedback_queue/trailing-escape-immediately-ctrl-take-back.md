# Escape immediately after Ctrl+C can take back a still-sending message instead of advancing to the visible turn

Reviewed commit: c664df93f8ccc23f61b7992cc5199504a06aba34

## TLDR

Pressing Ctrl+C and then Escape before the next message is acknowledged can remove that message from the queue when the
user meant to stop the visible turn.

## Details

Review messages-4/l5 at c664df93f8ccc23f61b7992cc5199504a06aba34

Revised after checking the parent. Its escape_shown explicitly skipped an ID already stopped by either key
(!self.asked_to_stop(id)). #6770 changed that guard to !sent.take_back. CONTRACT/direct-agents.md:855-861 and
crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:235-241 still direct a second press for the same in-flight prompt
with a turn shown to the turn. At crates/gui/farhelm-gui/src/direct_agent/view.rs:5306-5326,5410-5415 Ctrl+C records the
ID and names the visible turn as fallback. Before a reply Escape at :5060-5084,5107-5114 bypasses that stop and requests
TakeBack because outbox.rs:146-148 checks only retractions. Compare tests.rs:1941-1970, which repeats one key twice per
case, with the mixed order. With a permission pending on that turn ACP queues the new send
(crates/farhelm-supervisor/src/direct_agent/acp.rs:3539-3564,5823-5835). Ctrl+C cancels the turn and Escape can remove
the queued prompt while cancellation awaits a reply (:3685-3695). Restore the second-press check for the same sending ID
with a turn shown. Once listed, the prompt must remain retractable per tests.rs:3775-3804.

Suggested bucket: other, reversible unexpected take-back during a short overlap. Confidence: confirmed by source and
comparison to the prior mixed-key behavior.

Possible coverage: R-DBDAA step 2 gives sending prompts priority in general but does not exempt mixed presses from the
second-press clause.
