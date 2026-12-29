# With Skip on, single Replace can send before the screen reflects that a message no longer needs recovery

Reviewed commit: 1c09beda5c7eedbb01c6675a2bd1525471982762

## TLDR

With Skip enabled, a press can replace immediately even though the session still showed an at-risk message when the user
clicked.

## Details

Review composer-6/l2 at 1c09beda5c7eedbb01c6675a2bd1525471982762

Confirmed the live check survives. crates/gui/farhelm-gui/src/session_pane/header.rs:839-874 and
crates/gui/farhelm-gui/src/session_pane/card.rs:698-703,838-846 pass shown row and Skip, but
crates/gui/farhelm-gui/src/session_list/replace.rs:382-387 recomputes loss at activation. Compare
crates/gui/farhelm-gui/src/drafts.rs:1035-1060,1101-1104: settling a message can independently remove the last reason to
ask. R-DT3YT and R-CR7XB require the shown state for skipped actions. Capture the loss flag alongside the row for all
single entry points, refusing a mismatch until redrawn. Check a settlement before redraw under Skip. Synthesis confirms
the same issue for the row menu. crates/gui/farhelm-gui/src/session_list/menu.rs:769-797 freezes the row and Skip but no
loss flag, and crates/gui/farhelm-gui/src/session_list/replace.rs:299-315 passes these to begin. A prompt echo at
crates/gui/farhelm-gui/src/direct_agent/view.rs:3869-3894 changes outbox loss independently of the list row
(crates/gui/farhelm-gui/src/direct_agent/outbox.rs:793-798). The recovery example uses the expanded end-of-range loss
predicate. The live decision itself dates to #6955.

Suggested bucket: other. Confidence: confirmed by source for the snapshot mismatch. New losses still force a question,
so no established loss of draft text from this mismatch.

Possible coverage: none

## Review through 9fd21953

With confirmations skipped, a queue acknowledgment during a held Replace can remove the only warning and let the press
end the working session.

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review consent/l2 at `crates/gui/farhelm-gui/src/session_list/replace.rs:411`.

Change d4c66c2ea7efafc078eec27413574674aba2314a introduced the live recovery check. Reviewed
dd9ec631eab4b115ac166ea7ef52476c44c9ff05 does not bind it to the press.

In crates/gui/farhelm-gui/src/ session_pane/header.rs:632-638,1203-1216,833-867 uses the presented row and preference.
session_list/menu.rs:791-900 compares no local recovery state. session_list/replace.rs:381-382,410-416 decides whether
to ask from live replacement_loss. drafts.rs:1250-1274,1402-1405 and direct_agent/view.rs:1774-1785 count a sending text
prompt via direct_agent/outbox.rs:86-96. A saved Waiting prompt no longer counts. Trace an already working agent, empty
editor after queueing text, no tabs, same row and Skip on. A checkpoint acknowledgement for the queued message between
down and up can remove the sole reason to ask without changing row availability. The release can now send directly.
Freeze the need to ask with the action and still veto newly discovered losses. Check both sides of an acknowledgement
with unchanged row under R-DT3YT and R-G9KB0.

Reviewer priority — highest because Replace can end the working session and remove the old output without the question
required at press. The help itself does not explicitly promise a question, and the message has settled by release.
Confidence: confirmed source path, no execution. Further inspection resolved the acknowledgement premise.
direct_agent/view.rs:4164-4194 receives QueueUpdated and PromptsSaved directly on the agent stream.
direct_agent/outbox.rs:434-439,482-486,202-229 change Sending to Waiting then mark it saved or drop it without a
session-row update. session_list/menu.rs:942-965 has no corresponding live veto. The review judgment is that the
requirement to ask at press is a precondition under R-G9KB0 even where the button label stays unchanged. Synthesis
revision clarifying which acknowledgement matters: QueueUpdated alone leaves Waiting unsaved and still protected
(outbox.rs:86-96,434-439). No take-back, then PromptsSaved for that ID removes the entry or leaves saved Waiting,
neither counting as loss (202-229,482-486). drafts.rs:997-999,1275-1294 excludes ordinary queues on a working agent.
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:1445-1450, runtime.rs:2554-2579 and runtime/tests.rs:8594-8634
establish live notification separately from the row. It does not require a change to any compared field. menu.rs:993-999
and delete.rs:775-777 guard session operations, not outbox messages. delete.rs:446-448 does not force a question on
reliable, tabless work. Allow both frames to be presented while held, avoiding the early-input exception.
CONTRACT/destructive-consent.md:334-351 specifies consent from that render and CONTRACT/attachments.md:395-399
distinguishes unconfirmed from saved. prompt/CONTRACT.md:205-209,249-252 permits a live veto. The loss of protection is
for the old session, not an assertion of an unsaved message after its checkpoint. This is plain Replace, distinct from
launch/l2's modal count change. Additional direct test evidence (read only): direct_agent/tests.rs:1243-1267 explicitly
asserts replacement_loss true before save and false afterward with the same visible queue on an active turn. Lines
1270-1307 distinguish a later refusal. Start the press _after_ QueueUpdated, so only PromptsSaved intervenes.
direct_agent/view.rs:5380-5401 dispatches the message with place None on the attachment.
session_list/availability.rs:185-250,310-324 has no outbox blocker, and prompt.rs:1532-1555 reuses the mark when the
availability and compared action remain equal. The existing test checks loss but never presses Replace.

Possible overlap — R-WP6AH excludes saved queues once settled, but does not specify a mid-click transition.
