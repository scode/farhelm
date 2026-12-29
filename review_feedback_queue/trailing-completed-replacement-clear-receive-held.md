# A completed replacement /clear can receive held prompts across a host takeover

Reviewed commit: 6a14eb78efda24869ad0080499f599da11513e97

## TLDR

A message typed during a clear that fails can be sent automatically into a different viewer's new conversation.

## Details

The independent check rejected the proposed reduction to other. The recording rule for a disputed reduction puts this in
highest pending triage. Both reviewers now recommend high for an unintended instruction. No loss of work was
established.

Review messages-7/l3 at 6a14eb78efda24869ad0080499f599da11513e97

Source only. While the first desktop's stream is disconnected, another viewer can abandon the pending clear
(crates/farhelm-supervisor/src/direct_agent/acp.rs:3368) or see it fail, then successfully clear before the first
reconnects. Only successful openings advance the count (crates/farhelm-supervisor/src/direct_agent/runtime.rs:2634).
With no opening pending, crates/gui/farhelm-gui/src/direct_agent/view.rs:4275-86 supplies no opening ID.
outbox.rs:466-477,531-534 marks the batch ready and forgets the ID on a single increment. view.rs:4303-4345 sends it.
tests/clear_hold.rs:334-359 covers an intervening snapshot of the replacement still pending, missing the completed case.
R-A70GF (GUI CONTRACT.md:263-269) assumes one advance identifies the destination but also requires handback on
replacement. Keep a durable clear correlation ID in the request and resulting snapshot, return on ambiguity. Check that
same test sequence with the intermediate pending observation absent. Additional verification: the introducing revision's
outbox.rs:304-310 allowed any increase. The final single-step check fixes multiple successful clears but leaves
failed-then-successful attempts indistinguishable. A dropped agent stream alone preserves the UI session
(crates/farhelm-helm-client/CONTRACT.md:123-133,208-216). ACP returns to Ready on abandonment before opening
(acp.rs:3387-3405). The failure to hand back conflicts directly with
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2440-2443,2467-2475 (R-BWGME). Reachability correction: a second
window on the same helm retires the UI session (crates/gui/farhelm-gui/src/session.rs:9-16, drafts.rs:508-529),
excluding ordinary same-helm displacement. Two installations can instead take over the same SSH host in succession
(CONTRACT/hosts-connection.md:682-710, crates/farhelm-helm/src/manager.rs:6734). That replaces the host connection
independently of the UI channel. Retention verified: drafts.rs:508-529 keys the outbox by UI session and session ID,
view.rs:2886 reacquires it on remount. view.rs:3741-46,4607-15 closes only on transcript exit, failure or session loss.
A host connection break by itself does none of those. The first desktop can stay open while another helm takes over and
completes a replacement clear, then take the host back. Synthesis clarification: INTERNALS.md:275-282 (R-PKF9T) allows
successive owners of the same supervisor. A still-pending A at the same number remains held as expressly required by GUI
direct_agent/CONTRACT.md:262-269. Seeing B pending protects the batch only if A's ID was observed. view.rs:6591 starts
the hold before the pending reply. If it never arrives, outbox.rs:324-329,333-335 has no previous ID, so even a snapshot
while B is pending at the same number can bind the batch to B. This is why a request ID must exist at dispatch. Two
successes skip a number and return the message. Even where A's ID was observed, A ending without opening followed by B
opening before reattachment produces the single advance with no ID to compare. The single-advance rule is insufficient
to implement R-BWGME's handback and R-A70GF's replacement clause together. No objection to holding across reconnection
itself. R-A70GF:326-327 accepts losing unsaved prompts on app closure or a window connection reset. Neither occurs for
an SSH host takeover alone. The runtime test runtime/tests.rs:15144-15192 attaches during the original clear and checks
its answer, so it cannot distinguish these replacements. Priority revision: The earlier assessment gave too much weight
to the rarity of sequential SSH takeovers. The independent review opposed dropping or lowering the finding. I agree
because outbox.rs:466-477,531-534 and view.rs:4303-4345 establish automatic submission of an agent instruction into an
unintended conversation without a further user action.

Suggested bucket: high. This is a severe rare failure even though the takeover requirement narrows reachability. No loss
of work is established. Confidence: confirmed by static source analysis for a host taken back with the same running
session and the original desktop UI session intact. No runtime observation.

Possible coverage: R-A70GF prescribes a single advance but does not accept this ambiguity.

### Additional evidence from messages-8/l1

Scope clarification: outbox.rs:466-477 refutes release after multiple successful advances only. At lines 531-534 an
already completed replacement with just one advance loses the opening ID. messages-7/l3 establishes the separate SSH
takeover route under #6771, so defer that case there to avoid duplication. Not highest.

### Related report from messages-10/l4

If the requested clear fails while disconnected and a different clear succeeds before reconnect, Farhelm can send held
work to that other conversation without asking.

Review messages-10/l4 at fef83e68680886a269f5e6b5c933acd2bbb5abbf (incomplete fix, underlying behavior predates it)

Static trace at range end. The supported Take over operation can transfer a host and its sessions between installations
and back (CONTRACT/hosts-connection.md:126-133, crates/gui/farhelm-gui/src/hosts/remedies.rs:325-346). The first desktop
can retain its UI session and outbox across host disconnect (crates/gui/farhelm-gui/src/drafts.rs:509-529). With a held
message for opening A, the second owner gives up A or sees it fail, and completes B on the same run.
crates/farhelm-supervisor/src/direct_agent/acp.rs:3208 keeps the old conversation on failure. runtime.rs:2633-34
increments only on success. Reattachment now observes just one advance, no pending ID.
crates/gui/farhelm-gui/src/direct_agent/outbox.rs:466-477,529-534 makes the message ready and forgets A's ID.
view.rs:4275-86 only compares opening IDs while still pending, and 4303-4344 sends it. Compare
tests/clear_hold.rs:337-358, which observes B before completion. R-A70GF requires returning a failed clear's batch when
a replacement starts. The single-advance test alone cannot establish this. Carry a stable request identity through
successful opening and check it on release, covering a locally requested clear before PendingChanged as well.

Suggested bucket: high, an unintended agent instruction. No specific loss of work established. Confidence: confirmed by
source for sequential takeovers with both desktop-to-helm channels healthy.

Possible coverage: messages-7 l3 independently reports the same case. R-A70GF specifies the count check but also
requires return on replacement and gives no explicit exception.

Revision: Additional source confirms the host-unavailable path.
crates/gui/farhelm-gui/src/session_pane/unavailable.rs:365-375 treats OwnedElsewhere as disconnected,
session_pane.rs:863 sets inert, direct_agent/view.rs:3102-3144 preserves the hold and dispatches on lifting the veil.
Only a closed agent at view.rs:3741-46,4607-15 ends the hold here. A host takeover differs from displacing the UI on the
same helm. The latter resets the outbox. Confidence remains likely for sequential host transfers, with no runtime
checks. Synthesis revision supersedes the earlier uncertainty. crates/farhelm-helm/src/hosts.rs:2491-2503 and
manager.rs:4038-4053 arm the existing host row on its observed ownership revision, with the former owner back in the
eligible state at manager.rs:14298-14319. That closes the host link. It does not require a UI channel reset
(crates/gui/farhelm-gui/src/session.rs:258-308,409-415). Reopening the session resolves the same outbox by session key
(drafts.rs:522-530). A pending local hold never entered the host record (outbox.rs:239-266), so neither the host's
undelivered list nor normal recovery corrects the decision. On the single successful advance it bypasses the missing-ID
recovery branch. If the app and agent remain live and capacity is available, dispatch sends it. Merge with messages-7 l3
for triage. Additional path and spec clarification. crates/farhelm-supervisor/src/service/agent_relay.rs:579-626 retires
the former helm links on admission, without restarting any agent. R-HTCR3 and R-H8XBP distinguish stream loss from UI
displacement. This also affects a replacement still pending at reconnect if the original desktop sent its clear before
receiving its first PendingChanged. view.rs:6587-6591 sets a local hold with no ID, outbox.rs:320-333 cannot compare an
unknown prior ID, and view.rs:4284-4285 binds the replacement as the first observed opening. The same stable request
identity needs to cover this interval. Amend R-A70GF to require proof of which clear succeeded, since the exact single
advance is necessary but insufficient. Its instruction to give messages back on replacement still applies.
