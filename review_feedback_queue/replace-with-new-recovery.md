# Replace with can delete a newly refused message during hook setup when the original warning covered a draft

Reviewed commit: d4c66c2ea7efafc078eec27413574674aba2314a

## TLDR

A message can come back as failed while the launcher saves a setting. If a draft already existed, the launcher continues
deleting the original session without another answer.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review launch/l5 at `crates/gui/farhelm-gui/src/launcher/view.rs:2047`.

Change d4c66c2ea7efafc078eec27413574674aba2314a extended the pre-existing Boolean check from
1c09beda5c7eedbb01c6675a2bd1525471982762 to recovery. Survives 78022af1fded44ccedc072eed86502a6f9dd424e.

Source inspection under crates/gui/farhelm-gui/src. direct_agent/tests.rs:1270-1307 shows a saved queue becomes
recoverable upon refusal. With an occupied draft it remains a separate copy (direct_agent/view.rs:7581-7604,
drafts.rs:1271-1292). Choose Replace with and agree to hook setup while a draft alone counts. launcher/view.rs:2052-2059
stores only true and :2073-2081 shows the generic drafts.rs:961-962 warning. A refusal during that write leaves the bit
true. launcher/view/hook_question.rs:180-199,697-705 and launcher/view.rs:2417-2423 therefore let the launch proceed
despite the new copy. Compare launcher/replace_with_tests.rs:726-755 which only exercises false becoming true. Freeze
recovery identities with the answer and recheck with drafts.rs:1316-1361 after the write. This is the launcher hook
continuation, separate from yolo/l1 plain Replace and yolo/l2 batch. Verification of both endpoints:
crates/farhelm-supervisor/src/direct_agent/runtime.rs:2802-2818,5814-5826 privately returns the refused ID.
direct_agent/view.rs:4160-4163 and direct_agent/tests/undelivered.rs:480-504 show the recovery beside occupied text.
launcher/view/hook_question.rs:105-132,749-776 keeps the earlier answer through the preferences operation, then :697-698
launches using that answer under R-5BEXS (CONTRACT/agent-integration.md:388-400). The original agent may still be alive
or may just have stopped working. The original running guard can cover either.
crates/farhelm-helm/src/sessions.rs:6517-6539,6566-6576 deletes without a local recovery recheck. The same omission
applies to the launcher YOLO save via launcher/view/yolo_question.rs:780-793. Neither path runs plain Replace's baseline
comparison. The explicit per-copy requirement is specific to plain Replace, so applying the same scope to launcher
consent is a review judgment.

Reviewer priority — highest, deletion can strand the only recovery text. Confidence: confirmed by source for the missed
check, no execution.

Possible overlap — R-2PHC8 CONTRACT/sessions-lifecycle.md:680-687 and R-WP6AH protect recovery. R-WCVME
session_list/CONTRACT.md:639-644 explicitly requires per-copy consent for plain Replace. The launcher wording says “any”
but does not explicitly accept newly failed messages during a save.

## Review through e9b79ca5 (launch-6/l2)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

A saved queued message can become recoverable after the user sees Replace but before the app handles the click. If
another draft already triggered the warning, enabling Claude can continue to delete the session and that new recovery
copy.

Review report launch-6/l2 on 8a609aff58a320743a42720e738552d83c95797a

Revising the lead after tracing the refusal. Under crates/gui/farhelm-gui/src, direct_agent/view.rs:4562-64 and
direct_agent/outbox.rs:86-98,415-418,696-711 show why a saved prompt can start needing its local copy on refusal. With
an occupied editor this counts via direct_agent/view.rs:1887-1900 and drafts.rs:1292-96.
launcher/view.rs:2120-33,2238-42,4044-50 carries only a boolean for this loss from the frame. It stays true. Lines
2582-90 and 2440-46 therefore sample the additional ID as already authorized, so the check at 2462-65 passes after
saving. R-G9KB0, R-DT3YT and R-2PHC8 require the shown consent. The exception for another failed run concerns the stop
guard. Carry the loss set from presentation and reject newly at-risk IDs. Compare launcher/replace_with_tests.rs:316-338
which only covers refusal after dispatch of the preference write.

Revision after checking delivery. crates/farhelm-supervisor/src/direct_agent/runtime.rs:668-73,3052-61,6144-54 privately
returns the refused queued prompt to its attached sender instead of keeping it for other viewers.
direct_agent/view.rs:3710-20 keeps the stream even when inert, and 8168-92 places the returned prompt in history if the
editor already has text. This still counts until another submission. No change in session identity or delete guard is
required.

Synthesis extension confirming ownership and end-to-end loss. Use a Codex direct source, not a Claude source. A user
queues their own nonblank follow-up during a turn (direct_agent/view.rs:5803–22), then types another draft. After queue
listing and checkpoint the first message no longer counts (direct_agent/outbox.rs:86–95,434–40,482–85). Open Replace
with targeting Claude with folder trust on and the SDK switch off. The warning already appears for the second draft.
When the first turn completes, Codex can refuse the queued start without ever echoing the user's words
(crates/farhelm-supervisor/src/direct_agent/codex/input.rs:628–50,676–80 and tests.rs:1734–76). Let that private refusal
land during a held Launch click. The source program and tabs remain alive as before. Even a redraw can reuse the same
SourceAction at launcher/view.rs:4044–50. After the user enables Claude, successful replacement calls
launcher/launch.rs:1330 → session_list/replace.rs:693–700 → session_list/delete.rs:649–55. The old key is gone, the new
one does not carry its outbox, and drafts.rs:1426 stops counting the copy. This can be substantial original text
authored in the editor. The warning is generic (drafts.rs:982–83) and the question is whether that existing warning
covers another copy. The new code and regression test explicitly treat another copy as additional loss during the save.
The same presentation rule should apply before handler entry. Plain Replace also checks a boolean at
session_list/replace.rs:436–43 and only samples its own YOLO baseline later at 503. That shared weakness predates this
commit. This change adds an incomplete guard for the SDK continuation, not the original boolean.

Suggested bucket: highest because the newly returned message can be the only copy. Confidence: likely, source only.
Exact interleaving of the refusal with the unpresented frame is unobserved.

Possible cover: R-WCVME covers the parallel plain Replace YOLO flow. Clarification after comparing the two paths:
session_list/replace.rs:217–19 describes one warning for both kinds of text and drafts.rs:982–83 says “You'll lose any
unsent draft or copies of failed or unconfirmed messages.” The initial warning need not change words. But the handler
uses the actual IDs to decide whether to dispatch after SDK consent, so those are command-determining state per R-DT3YT.
session_list/lifecycle_tests.rs:2662–64 and launcher/replace_with_tests.rs:297–300 support distinguishing copies. No
explicit acceptance of a stale press found. The normal live status change does not require a new stop warning
(session_list/delete.rs:88–105 and session_list/replace.rs:190–207).

Proposed drop: none

### launch-1/f1

A queued message can come back while the user is replacing a live session. A warning about another draft can authorize
deleting the only recoverable copy of that message.

Review report launch-1/f1 on 181c18e1fa24a35425e53e3208daa1de0a754f12 Attribution correction after line history review:
#7482 introduced enable_and_launch at launcher/view.rs:2429 using the pre-existing boolean guard.
8a609aff58a320743a42720e738552d83c95797a partially fixed the save interval by adding the ID baseline at 2445 but still
takes it after the frame.

Source only. In crates/farhelm-supervisor/src/direct_agent/codex/input.rs:408-425,677 a queued start can be refused.
runtime.rs:3052-3061,6147-6155 returns it privately by ID to an attached sender. Under crates/gui/farhelm-gui/src,
direct_agent/outbox.rs:86-98,415-418,696-711 distinguishes a checkpointed waiting message from this returned one. With
another draft already occupying the editor, direct_agent/view.rs:4562-64,8168-92,1887-1900 keeps it as active recovery
even when its place is History. It is user-authored text, potentially lengthy, not just a form value or retired history
entry (CONTRACT/attachments.md R-WP6AH). The source can stay live with no tab change. If refusal arrives after
presentation and before Launch handles the press, launcher/view.rs:2120-33,2238-42,4815-34 carries only a true loss bit.
Lines 2443-46 sample the new ID as covered, so 2462-65 admits it after enabling Claude. Deleting the source strands its
session-keyed recovery (drafts.rs:847-857,1337-1384,1426). Carry the displayed loss set into consent and reject
additions. Compare launcher/replace_with_tests.rs:316-338, which injects only during the save. R-G9KB0, R-DT3YT and
R-2PHC8 require presentation.

Additional source evidence for a normal sequence: A user queues a long message in a working Codex session, starts
another draft, opens Replace with, and selects Claude. When the old turn ends the queued start can receive a definitive
RPC refusal (codex/input.rs:584-638,677,865-883,1207-1215 and codex/tests.rs:1734). This retires a turn without ending
the agent. With unchanged tabs the live DeleteGuard stays the same across Working and Idle
(crates/farhelm-proto/src/lib.rs:4030-4038, launcher/view.rs:3210-18). The covered view continues receiving output
(direct_agent/view.rs:3710-20). direct_agent/tests/undelivered.rs:482-518 explicitly distinguishes an active recovery
note from ordinary history after the next submission. No further submission is needed to complete Replace. The warning
says “any” but it was rendered before this copy needed local recovery. This revises the record to substantiate the
live-session premise.

Suggested bucket: highest because the only recoverable copy of user work can be lost. Confidence: likely. The ordering
of delivery and input is inferred from source, not observed.

Possible cover: launch-6/l2, same issue. R-WCVME covers plain Replace.

Proposed drop: none

### launch-3/l3

While the user presses Replace with Claude, an earlier queued message can fail. If a draft already triggered the loss
warning, enabling Claude can delete the only session where the failed message is recoverable.

Review report launch-3/l3 on 181c18e1fa24a35425e53e3208daa1de0a754f12

Revision after line attribution. The first commit introduced continuation at launcher/view.rs:2586-2590.
8a609aff58a320743a42720e738552d83c95797a partially repaired it at 2439-2447 but sampled after the press began. The live
source can go from working to idle without changing consent because launcher/view.rs:3210-3213 tests work only for
Restart with and session_list/replace.rs:190-206 retains the live program and tabs warning. drafts.rs:1251-1265 keeps
inaccessible state in memory, so loss means stranding, not immediate erasure. Additional checks:
crates/farhelm-proto/src/lib.rs:4030-4037 uses ended state, failed run and tabs, so idle and running remain equivalent.
The warning says “You'll lose any unsent draft or copies of failed or unconfirmed messages.” (drafts.rs:982-983). The
saved queue was neither failed nor unconfirmed when shown. The new check's rationale in launcher/view.rs:2439-2441 and
the consent test explicitly distinguish newly returned copies even with those same words. Cross-check of launch-6/l2. A
user queues text during a Codex turn, leaves another draft in the editor and opens Replace with Claude on a supported
host with trust enabled and SDK consent off. The saved queue does not count yet (CONTRACT/attachments.md:404-408,
R-WP6AH). A rejected queued turn/start returns the message without an echo
(crates/farhelm-supervisor/src/direct_agent/codex/input.rs:135,676-680,861-867, codex/tests.rs:1734-1776).
runtime.rs:3052-3061,6144-6154 routes the refusal privately to the attached app. Under crates/gui/farhelm-gui/src,
direct_agent/outbox.rs:86-98,202-213,415-418 and direct_agent/view.rs:1887-1900,4562-4564,8168-8192 retain the text as
active recovery even with an occupied editor. If that happens between mouse down and release,
launcher/view.rs:2120-2133,4030-4050,4824-4836 still has the same true loss flag and live-source delete permission.
Lines 2443-2446 now include the new ID in the baseline, so 2462-2466 cannot reject it after acceptance. Replacement
creates a new ID and removes access to the old session (drafts.rs:1251-1265,1417). Keep the set of covered IDs from the
presented action through consent and reject additions before dispatch. launcher/replace_with_tests.rs:316-338 checks
only a later refusal during the save. The new continuation inherits the boolean limitation of older Replace code.

Suggested bucket: highest, a user's queued message can contain substantial original work and a successful replacement
can strand its only copy. Confidence: likely from source, event ordering not observed.

Possible cover: launch-6/l2, R-2PHC8, R-DT3YT, R-G9KB0 and parallel plain Replace R-WCVME.

Proposed drop: none
