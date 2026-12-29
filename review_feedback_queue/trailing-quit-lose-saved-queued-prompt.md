# Quit can lose a saved queued prompt after Codex rejects it but before the app receives the refusal

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

A user can lose an entire queued message without a quit warning. Codex has refused it, the host saved only its ID and
the app still treats it as safely queued.

## Details

Review codex-5/l5 at 88d4fd3346988017f7e2ef337539e8392c5fb834

Trace an otherwise empty session draft after Queue and a save. Under crates/gui/farhelm-gui/src/direct_agent/,
outbox.rs:389-394 marks the entry Seen(Waiting). view.rs:3905-16 never moves it out of Waiting when it disappears from
the queue at dispatch. In crates/farhelm-supervisor/src/direct_agent/, codex/input.rs:406-423,623-657 removes it then
reports rejection without echo. runtime.rs:2595-2605 saves Refused while the attachment exists, omitting it from the
undelivered list. prompts.rs:48-67 stores no text. The private return only follows the checkpoint at
runtime.rs:5329-5347. Quit after this decision but before receipt loses the desktop copy. GUI outbox.rs:84-90 exempts
saved Waiting, unlike unanswered Sent, so view.rs:1581-87 and ../drafts.rs:1036-42 miss it. Mark departed queue IDs as
awaiting acceptance for exit protection. To cover disconnect before the queue update too, keep a host copy until the app
acknowledges return or otherwise preserve recoverability. Additional verification of the quit caller and test gap:
crates/gui/farhelm-gui/src/desktop/quit.rs:94 uses drafts.rs:1067-1095, whose recovery alternative at 1043-1060 cannot
restore an emptied queue on a running session. direct_agent/tests.rs:1291-1306 jumps straight from saved queue to
private refusal without the intermediate queue removal or an exit check in that interval. Synthesis confirms the durable
recovery boundary. At crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2964 and runtime.rs:2595-2605 an already
absent attachment gets undelivered recovery, but an attachment still present at rejection selects private return.
prompts.rs:79-80 excludes Refused from open entries. runtime.rs:1830-50,1942-55,1972-2013 therefore skips it for both
unsaved recovery and Restart, even if the private channel subsequently vanishes at 5336-47. What survives Quit is the
saved disposition by ID, without a queue entry, echo or undelivered text. The app's per-session drafts and history are
process-local (crates/gui/farhelm-gui/src/drafts.rs:707,855-866). R-A70GF's saved Refused row at
direct_agent/CONTRACT.md:252 needs that local copy. l1 only covers reattachment within that process. Contract
clarification: CONTRACT/direct-agents.md:814-825 protects Up after app close for losses on run end, failure, session
loss or Restart. Keep the run alive here. A conclusive private refusal is already settled before any later end and is
not on that durable list. The last queue in desktop memory is explicitly limited to this UI session.
CONTRACT/attachments.md:390-405 exempts ordinary saved queues, but an unanswered dispatched message now depends on a
local copy. desktop/quit.rs:122-137 can still ask the ordinary Quit question. What is missing is the discard warning.

Suggested bucket: highest, the only copy of a potentially substantial authored prompt can disappear. Confidence:
confirmed by static source. Severity depends on the message being substantive rather than momentary form input.

Possible coverage: R-WP6AH excludes ordinary saved queues, but this prompt already left the queue. R-A70GF permits loss
before saving, here the host already saved the queued message.

### Related report from codex-13/l6

Quitting while a saved message is being returned can silently lose its text.

Review codex-13/l6 at 88d4fd3346988017f7e2ef337539e8392c5fb834

Independent comparison resolves the recovery question. Under crates/farhelm-supervisor/src/direct_agent,
codex/input.rs:406-423,623-657 removes the queued payload, takes the submission and echoes only on acceptance.
runtime.rs:2595-2606 uses the undelivered list only if the route is already gone. Otherwise prompts.rs:48-67 records ID
and state without text, and runtime.rs:5336-5347 later sends only an ID and explanation. Under
crates/gui/farhelm-gui/src, drafts.rs:739-753,1026-1095 keeps history in app memory and ignores a saved Waiting copy via
direct_agent/outbox.rs:84-94,389-394. R-A70GF’s saved Refused row presumes an existing local copy. A fresh app cannot
reconstruct it. Preserve a recoverable host copy until acknowledged. R-WP6AH excludes ordinary saved queues but the
message already left this one. Synthesis clarification from the full rule details:
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2963-2967 (R-ACCKR) explicitly selects Refused for a connected
sender and Undelivered for a departed one. The saved record tells a reconnecting sender only the disposition.
crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:1285-1305 (R-F8PMQ) ends local history with the UI session.
CONTRACT.md:326-327 (R-A70GF) accepts loss of a prompt “that the host has not saved”, which does not describe an
acknowledged saved queue. Address the handoff in the spec too.

Suggested bucket: highest, authored work can be lost. Confidence: confirmed by static source.

Possible coverage: codex-5 l5, same issue, use as supporting evidence.

### Related report from codex-16/f3

Quitting during the return of a previously saved message can lose substantial authored text without warning.

Review codex-16/f3 at 88d4fd3346988017f7e2ef337539e8392c5fb834

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:2963-2968 and runtime.rs:2595-2606 distinguish an absent
sender (listed as undelivered) from one present at rejection (Refused by ID). prompts.rs:48-67 holds no text,
runtime.rs:5329-5347 sends only the ID and generic refusal after saving. Under crates/gui/farhelm-gui/src/,
direct_agent/view.rs:3905-3916 leaves a removed queue entry Waiting. direct_agent/outbox.rs:84-90,389-394 and
drafts.rs:1036-1095 skip it when saved. Check Quit after queue departure and rejection but before private return with an
otherwise empty editor. Protect departed queue IDs until acceptance or durable return. CONTRACT/attachments.md:390-399
excludes ordinary saved queues, but this entry is no longer queued. The general undelivered recovery rule does not
rescue a private refusal. Quit verification: CONTRACT/direct-agents.md:814-835 protects listed losses across app exits
and distinguishes private refusals. GUI drafts.rs:52-67, direct_agent/outbox.rs:179-190,435-459 keep a copy only for the
current UI session. The saved refusal tells that existing outbox to return its own text on reconnect. A fresh app has no
such entry. desktop/quit.rs:94 relies on drafts::unfinished. A host rejection before attachment loss differs from
rejecting after Quit, when the undelivered list does preserve the message. No explicit accepted loss covers the former.

Suggested bucket: highest, the user may lose a substantive message. Confidence: confirmed by static source only.

Possible coverage: codex-5 l5 (same issue, consolidate)

### Related report from messages-8/l6

A queued message can start a turn and then be rejected. Quitting before the app receives that rejection can discard the
only copy without warning.

Review messages-8/l6 at 0b0869dc04889203b9eb2a170f8f1f960d66c367 (later change to the outbox introduced by
6a14eb78efda24869ad0080499f599da11513e97, route to #7151 reviewer).

Static source at range end. Under crates/gui/farhelm-gui/src/direct_agent, view.rs:3905-3916 updates only IDs still
listed or explicitly retracted. outbox.rs:389-395,179-190 retains a saved Codex submission as Waiting. When it leaves
the queue for dispatch, no transition to Sent occurs until echo. Compare a reconnect showing Sent unread
(outbox.rs:492-505, tests at 603-610). For live removal needs_local_copy at 84-91 remains false, view.rs:1581-1587 and
../drafts.rs:1026-1061 omit the warning with an otherwise empty draft and ordinary running session. In
crates/farhelm-supervisor/src/direct_agent/codex/input.rs:406-423,516-526,611-628 dequeue and turn start precede
acceptance. If Codex refuses while still attached, runtime.rs:2590-2613 records Refused and queues only the ID,
bypassing undelivered storage. Quit after that decision but before private notification loses the only text. Trace that
interval against R-ACCKR and R-WP6AH. Track removal of a locally submitted queued Codex prompt pending acceptance,
distinguishing retractions and listed losses, and check quit parity with a Sent unread snapshot. Revision reason:
confirmed the exit and refusal paths. codex/input.rs:653-657 marks the rejection. runtime.rs:5329-5349,5362-5379 delays
private notification until checkpoint acceptance and sends only ID and fixed words, with no fallback if the route
disappeared. crates/gui/farhelm-gui/src/drafts.rs:1067-1096 feeds desktop/quit.rs:91-115,220-231, which permits exit
immediately for an empty loss set. The previous classifier in #7151's parent counted both Waiting and Sent when awaiting
acceptance.

Suggested bucket: highest, potentially substantial submitted work lost. Confidence: likely, static only, assumes exit
can complete before a pending private refusal reaches the GUI. Revision reason: compare adjacent reports.
../drafts.rs:901-903,1035-1061 restricts queue recovery to Interrupted. view.rs:4105-4122 replaces the last queue even
with an empty list. ../session_pane/card.rs:473-505 then has no such message to copy. This route requires neither an
interruption nor Restart, so the interrupted warning (lifecycle-8 l4) and Restart advice (hosts-4 l6) do not resolve it.

Possible coverage: Codex-5 l5 appears to overlap per coordinator, consolidate the same refusal window. R-WP6AH excludes
ordinary saved queues and history alone, but the queue no longer holds this submission and the turn has started. R-A70GF
accepts losing unsaved prompts on exit, whereas this queue entry was saved.

### Related report from messages-11/l5

Quitting while a queued message is being refused can silently lose the message.

Review messages-11/l5 at 0b0869dc04889203b9eb2a170f8f1f960d66c367 (later interaction with #6773)

Source analysis. crates/farhelm-supervisor/src/direct_agent/runtime.rs:2590-2613,5334-5349,5373-5385 marks a refusal for
a connected sender, saves Refused without adding its text to the undelivered list and only then sends a private refusal.
During this gap the sender sees a saved Waiting item.
crates/gui/farhelm-gui/src/direct_agent/outbox.rs:89,186-190,389-395,636-655 keeps the payload but excludes it from the
quit check until refusal arrives. direct_agent/view.rs:1581-1587,3901-3904 cannot protect that copy before the event. On
quit no new viewer has the outbox, and the record carries only the disposition. Verify by tracing the waiting interval
in a_refused_queued_start_outlives_an_older_listing through the supervisor save. Keep refused text recoverable on the
host until the sender has taken responsibility, or protect the local copy through settlement. A save alone with the
window open does retain the entry under Steer. Synthesis evidence: a held steer expires on turn end
(crates/farhelm-supervisor/src/direct_agent/codex/input.rs:133,283,885). The sender can quit during checkpointing while
the old queue is still shown. crates/gui/farhelm-gui/src/drafts.rs:1026-1057 checks outbox recovery but excludes the
ordinary live queue. The refusal therefore needs no transport failure to lose the text.

Suggested bucket: highest, submitted user work can be lost. Confidence: confirmed by source, no runtime observation.

Possible coverage: Discovery confirms common defect with codex-5/l5. Consolidate the held steer and dispatched Queue
triggers, correcting attribution for the warning regression. The diff of 0b0869dc0 at outbox.rs:77-104,631-655
explicitly removed saved Waiting protection and inverted the regression assertion. 88d4fd334 introduced the Codex path,
not this later warning change. R-WP6AH ignores ordinary saved queues, but this queue entry has already been refused on
the host. R-ACCKR relies on the sender remaining available.

### Related report from messages-13/l5

Quitting after a queued message has been released and rejected, but before the rejection reaches the app, can silently
lose the entire message.

Review messages-13/l5 at 0b0869dc04889203b9eb2a170f8f1f960d66c367 reversed the protection introduced in
d4c66c2ea7efafc078eec27413574674aba2314a.

crates/gui/farhelm-gui/src/direct_agent/outbox.rs:249-266,389-395,435-438 retain the saved waiting entry for an
acceptance answer. view.rs:3901-3916,3961-3965 replaces the remembered queue but does not move an absent ID out of
Waiting. outbox.rs:84-94 therefore suppresses the warning even after removal.
crates/farhelm-supervisor/src/direct_agent/runtime.rs:2595-2606,5329-5344 records Refused for an attached sender and
publishes public changes before the private ID-only refusal. R-ACCKR makes that outcome durable without putting the text
in undelivered. Quit loses the local outbox before the return ever appears. This is neither history alone nor an
ordinary saved queue under R-WP6AH. Check the omission between outbox.rs:649 and 650 in the existing test. Account for
absent waiting IDs as pending acceptance until echo, refusal or other settlement. Preserve exemptions for genuinely
queued entries. Additional source verification:
crates/farhelm-supervisor/src/direct_agent/codex/input.rs:129-134,281-291 removes held steers when the turn ends, emits
a queue change and routes their IDs for refusal. crates/gui/farhelm-gui/src/direct_agent/tests.rs:1273-1308 goes
straight from saved and held to private refusal, skipping the public removal. The missing interval is observable
independently of a stale UI frame.

Suggested bucket: highest, substantial submitted writing can be lost. Confidence: confirmed from source, no execution.

Possible coverage: Codex-5 l5, messages-8 l6. Separate from f1.

### Related report from messages-14/l1

After the message leaves the queue, quitting before a refusal arrives can discard its only copy without asking.

Review messages-14/l1 at 0b0869dc04889203b9eb2a170f8f1f960d66c367

Confirmed by static source, revising the provisional dispatch trace. Under crates/farhelm-supervisor/src/direct_agent/,
codex/input.rs:379-381,406-423 dequeues and publishes the shortened queue before dispatch. Acceptance alone echoes text
at :625-628. Rejection at :654 returns privately if the sender still exists (runtime.rs:2590-2605). That branch saves
only a Refused record without text (prompts.rs:48-67), omits the undelivered fallback and waits for checkpoint before
publishing the private ID (runtime.rs:2610-2614,5334-5348). Under crates/gui/farhelm-gui/src/,
direct_agent/view.rs:3905-3916,3963-3965 updates only IDs still listed or explicitly retracted. Thus
direct_agent/outbox.rs:389-405 leaves a departed, previously saved Queue submission Waiting until echo or refusal. Lines
84-90 now suppress its warning even while dispatch awaits acceptance, unlike reattachment at :492-505.
drafts.rs:1030-1058 and desktop/quit.rs:94,229 allow immediate exit after the supervisor chose private refusal and
before delivery. Check the saved-queue test with an intervening empty QueueUpdated before the refusal. Track dispatch
separately when an awaiting-acceptance ID leaves a live queue, keeping ordinary saved waiting IDs exempt. Synthesis
confirms the shipped route. runtime.rs:4991-4999 retains the sender for viewer submissions. Supervisor
direct_agent/CONTRACT.md:2956-2968,2984-2988 requires private settlement and distinguishes dispatch from echo. GUI
direct_agent/CONTRACT.md:224-228,250 requires retaining this copy. It is still actively tracked for return, even though
outbox.rs:113-116 no longer gives it a sending row. The quit confirmation presentation guard (prompt.rs:938-958) cannot
help because desktop/quit.rs:229 skips asking altogether. direct_agent/tests.rs:1273-1311 checks before and after
refusal but skips dispatch. No execution.

Suggested bucket: highest, the only copy of user writing can be discarded Confidence: confirmed by source

Possible coverage: R-WP6AH (CONTRACT/attachments.md) excludes ordinary saved queues, not pending sends. Same route
independently flagged by messages-8 l6 and codex-5 l5 per coordinator.

### Related report from chat-5/l7

When a saved queued message goes to Codex and is rejected, quitting before the refusal reaches the desktop can lose the
message without warning.

Review chat-5/l7 at 0b0869dc04889203b9eb2a170f8f1f960d66c367 (#7151, neighbouring change)

Synthesis confirms the neighbour reports by source. crates/farhelm-supervisor/src/direct_agent/codex/input.rs:406–423
removes the message before the reply, :625–628,653–657 only echoes on acceptance. runtime.rs:2741–2744 marks Sent. At
:2590–2606 a rejection with a live sender records Refused and queues a private ID instead of storing undelivered
contents. The checkpoint precedes delivery (:2609–2614,5337–5350), prompts.rs:521–536 supplies no text. Quit between
that decision and receiving the return. In crates/gui/farhelm-gui/src/direct_agent/view.rs:3905–3916 only listed or
retracted IDs update the outbox, so a departed ID remains Waiting. outbox.rs:179–191 keeps the payload but :84–90
excludes saved Waiting from quit protection via view.rs:1581–1587 and drafts.rs:1035–1040. Compare the Sent snapshot
assertion at outbox.rs:599–610. Track known queue departures pending acceptance and protect them as unread sends until
resolved. A reconnect note cannot recover a payload after app exit.

Suggested bucket: highest, potentially substantial user-authored text lost. Confidence: confirmed by source for refusal
routed before quit with private delivery still pending. If already detached on refusal the host instead retains
undelivered content.

Possible coverage: messages-8 l6, codex-5 l5. R-WP6AH ignores ordinary saved queues and history alone. This is an
outstanding dispatched send, though the UI may lack an indication after removal.
