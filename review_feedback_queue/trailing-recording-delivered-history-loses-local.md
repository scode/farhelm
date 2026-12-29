# A recording delivered only into history loses its local recovery copy before reaching the chat draft

Reviewed commit: c3967540ea92e281cd7677106229cb8dc058c879

## TLDR

Edit a recalled prompt while a voice upload finishes and Farhelm can delete the saved recording even though the audio
never reached the current draft. Quitting then loses the in-app way back to it.

## Details

Reviewers differed on priority. This entry keeps the higher assessment (highest). The narrower assessment below applies
if the additional consequence cannot occur.

Review messages-15/l7 at c3967540ea92e281cd7677106229cb8dc058c879

Under crates/gui/farhelm-gui/src/, direct_agent/tests/undelivered.rs:673-697 explicitly expects the local recording
gone, the editor chipless and the WAV only under Up. direct_agent/view.rs:6129-36 displaces the upload. At 7012-27 and
drafts.rs:822-839 the only recipient is a history entry. Even with shown false, view.rs:7076-78 calls
voice/recordings.rs:476-478,655-660, removing the holder and ordering disk deletion. An empty successor (Ctrl+C on
recalled text) leaves no draft warning either, drafts.rs:1067-1086 and CONTRACT/attachments.md:390-398.
CONTRACT/voice-dictation.md:289-296 requires delivery into the chat view's draft before deletion. R-F8PMQ distinguishes
history from that draft. Retain the recording for explicit Send when only history receives it, or defer deletion until
actual delivery and reconcile the test. Verify the existing test's path across Quit before Up. Static analysis only.

Suggested bucket: highest, deletion of the user's durable local speech and loss of in-app recovery. The temporary host
WAV remains until session deletion, so permanent loss of every copy is not established. Flagging uncertainty over
whether that reduces severity. Confidence: confirmed source path. Whether history should qualify as delivery needs
reconciliation.

Possible coverage: R-04EA0 preserves ownership and R-WP6AH excludes history alone from Quit checks. Neither explicitly
accepts deleting an undelivered recording. R-3J7J9 allows draft loss after delivery.

Possible overlap with CONTRACT/voice-dictation.md — R-3J7J9: Keeping a recording. The displaced slot owner receives
audio in history only. The delivery rule does not clearly classify that owner as a current draft.

### Additional evidence from messages-2/c3

Correction to synthesis after checking messages-16/l4. R-04EA0 at direct_agent/INTERNALS.md:1427-1429 resolves placement
only. R-27FD6 at CONTRACT/voice-dictation.md:469-478 names shown, recalled and set-aside drafts, without saying whether
historical placement suffices for R-3J7J9 deletion. The test at direct_agent/tests/undelivered.rs:670-696 proves receipt
under Up but not survival of Quit. Already recorded for #7119 by messages-16/l4, messages-15/l7 and composer-4/l5. No
duplicate for #6948, which leaves the owner decision unchanged. Not highest on established facts as the host retains the
WAV.

### Additional evidence from messages-8/l7

Correction: my previous refutation addressed immediate recall only. tests/undelivered.rs:673-697 establishes Up recovery
but not persistence. The neighbouring records trace a separate subsequent Replace deleting the host file after local
deletion, so immediate recall cannot disprove potential highest impact. Set aside here as already recorded by those
reviewers for c3967540, outside #6771. R-04EA0 assigns the receiving slot but does not explicitly settle the R-3J7J9
deletion question.

### Related report from messages-11/l6

A recording can disappear from the recovery bar and local storage without ever reaching the current draft. Quitting
loses the history entry.

Review messages-11/l6 at c3967540ea92e281cd7677106229cb8dc058c879 (messages-2 overlap, later than #6773)

Source only. crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs:669-697 explicitly expects no kept recording
and no current chip after editing a recalled entry during upload. view.rs:7012-7052,7069-7079 calls delivered even for
an unshown history index. R-3J7J9 requires delivery to the chat draft, and R-F8PMQ distinguishes history from that
draft. Keep the recording available for explicit Send when only an unshown history entry could receive it. Check that
the bar survives this sequence and a new UI session. Synthesis evidence: crates/gui/farhelm-gui/src/drafts.rs:828-831
targets the history vector, excluded from unfinished input at 1026-1030. voice/recordings.rs:476-478,655-661 removes
memory and requests disk deletion. This differs from attaching to the retained draft set aside during an ongoing walk.
R-1S9PD (direct_agent/INTERNALS.md:1219-1222,1243-1248) specifically assigns ordinary uploads to history and points
dictation to the set-aside draft. It gives no exception to R-3J7J9 for dictation delivered only into history.

Suggested bucket: highest on reassessment. The local recording is user work and the normal recovery path is lost on
Quit. Whether the user can independently locate the uploaded host file is uncertain, so this may warrant high if it
remains readily recoverable. Confidence: confirmed for displacement and retirement, likely for contract violation.
R-04EA0 says “Insert the instruction with the recording on the draft that owns that slot” and R-F8PMQ says “Keep its
meaning, chips and recordings” when moving that draft to history. These support placement. They do not explicitly say
that delivery solely into history authorizes deleting the local copy. R-F8PMQ says “history alone never counts” for
Quit. Clarify that boundary in the fix. Host deletion is not claimed.

Possible coverage: Discovery confirms exact duplicate messages-15/l7, same commit, test and recipient. Consolidate with
that record. Also messages-2, R-1S9PD keeps an upload with a displaced draft but does not make history the active draft.

Possible overlap with CONTRACT/voice-dictation.md — R-3J7J9: Keeping a recording. Delivery requires the chat draft. Slot
ownership under R-04EA0 does not settle whether history alone qualifies for deleting the local copy.

### Related report from messages-16/l4

If the user edits a recalled message during a voice upload, the recording can go only into history. Its saved local copy
disappears, and quitting can leave no way to recall it in Farhelm. The uploaded WAV remains on the host.

Review messages-16/l4 at c3967540ea92e281cd7677106229cb8dc058c879

Static inspection of crates/gui/farhelm-gui/src/direct_agent/view.rs:6129-6137,7012-7052,7069-7078. The displaced
receiving draft has a history index. With no walk showing it, the branch writes only to history then calls delivered
unconditionally. voice/recordings.rs:476-478,654-660 drops the samples and queues disk deletion.
direct_agent/tests/undelivered.rs:673-698 specifically expects the kept recording gone before Up. If the edited draft is
cleared with Ctrl+C, drafts.rs:1026-1061 excludes history from Quit by design after 0b0869dc0.
CONTRACT/voice-dictation.md:289-294 R-3J7J9 defines delivery as the host having the file and the prompt being in the
chat view's draft. R-27FD6 names shown, recalled and set-aside drafts. R-F8PMQ distinguishes the kept draft from
history. Clarify whether a history-only entry can count as delivery. If it cannot, keep the recording with its existing
uploaded path until a real handoff, avoiding duplicate sends. Verify the distinction by comparing the cited test with
the set-aside case at direct_agent/tests.rs:13024.

Suggested bucket: other. Loss of the in-app recovery path is established, permanent audio loss is not. R-FGZ0Q keeps the
uploaded file on the host. Confidence: confirmed source behavior, ambiguous product meaning of draft.

Possible coverage: R-04EA0 and R-1S9PD keep an upload with its owning draft even after displacement. Neither explicitly
says history alone authorizes removing the saved recording. R-WP6AH deliberately ignores history for Quit. Compare
messages-2.

Possible overlap with CONTRACT/voice-dictation.md — R-3J7J9: Keeping a recording. The host WAV survives but history
alone receives the instruction. Whether that permits local retirement under the draft delivery rule is unresolved.

### Related report from composer-2/l2

When an upload finishes after the user edits a recalled message, the recording can go only into history. Farhelm removes
the local recording. Replacing the session can then remove the remaining audio without an audio warning.

Review composer-2/l2 at c3967540ea92e281cd7677106229cb8dc058c879 (#7119, interaction requested by Messages-2).

Source only. Under crates/gui/farhelm-gui/src/, direct_agent/view.rs:6121-6137 and terminal/attachments.rs:1262-1273
move pending uploads to history. terminal/attachments.rs:1537-1565 carries that index for audio. drafts.rs:828-839
updates history alone. direct_agent/view.rs:7012-7078 calls delivered even when that entry is not shown.
voice/recordings.rs:476-478,655-661 remove the recording and schedule disk deletion.
direct_agent/tests/undelivered.rs:673-698 explicitly expects that handoff. Extended after checking the shipped
no-warning path. Ctrl+C on a recalled text entry displaces the original draft and empties the editor
(direct_agent/view.rs:2475-2479,2504-2509,6129-6137). The same displacement as in the edit test now leaves no current
text. CONTRACT/attachments.md:391-397 excludes history from unfinished input. drafts.rs:1026-1030,1101-1105 and
session_list/replace.rs:360,393 ignore history. session_list/lifecycle_tests.rs:476-491 confirms a reliably ended
session without tabs is eligible for skipped Replace with only history. The user can Stop after upload, then Replace.
R-FSQB0 calls the owner the receiving draft even when not shown, supporting a broader reading of delivery, but does not
expressly address the last local audio copy. crates/farhelm-helm/src/sessions.rs:6525 and
crates/farhelm-supervisor/src/service/teardown.rs:1282-1290 delete the source files. CONTRACT/voice-dictation.md:289-295
defines delivery as reaching the chat view's draft. Lines 468-478 include shown, recalled or set-aside drafts but do not
clearly say whether a displaced history-only entry still qualifies. R-04EA0 assigns the slot to the receiving draft.
R-F8PMQ distinguishes history from the kept draft. Confirm intended meaning with maintainer. If history alone is
insufficient, keep the recording available for a new Send on displacement, and test the local copy through quit and
Replace. Otherwise specify that delivery to history alone ends recovery.

Suggested bucket: highest, because Replace can remove both copies of original speech. Confidence: likely behavior by
source, uncertain whether the delivery definition authorizes it.

Possible coverage: R-3J7J9, R-27FD6, R-04EA0, R-WP6AH, R-MSEN9. Coordinate with Messages-2 to avoid duplicate reporting.

Possible overlap with CONTRACT/voice-dictation.md — R-3J7J9: Keeping a recording. R-04EA0 retains ownership but R-27FD6
does not clearly include history-only delivery. Replace can then remove the host file after the local copy is retired.

### Related report from composer-4/l5

A recording can leave the recovery bar without ever appearing in the current draft. Quitting can then forget the prompt
and its file reference. The host still has the audio.

Review composer-4/l5 at c3967540ea92e281cd7677106229cb8dc058c879 (neighbouring history work, not #6821).

Static source under crates/gui/farhelm-gui/src. direct_agent/view.rs:6103-6142 and terminal/attachments.rs:1262-1272
transfer pending uploads to a displaced draft. drafts.rs:828-831 chooses history alone for a displaced slot.
direct_agent/view.rs:7012-7079 adds the instruction there and invokes voice/recordings.rs:474-478 even if never shown.
R-3J7J9 requires “the prompt is in the agent’s terminal ... or in the chat view’s draft” before releasing local
recovery. R-F8PMQ and CONTRACT/attachments.md:394-396 exclude history alone from exit warnings. R-04EA0 explicitly
assigns the instruction to the owning draft. tests/undelivered.rs:669-697 explicitly requires release into history,
absence from both the current editor and kept recordings, and recovery with Up. This confirms intended history routing,
so this is a specification clarification for Messages-2. What is unclear is whether a history-only draft qualifies for
delivery. Clarify this in R-3J7J9 and, if excluded, keep the local recording until accepted into a qualifying draft.
Ordinary files have no equivalent local recording handoff. The admission of delayed clipboard files happens before
upload ownership is fixed (view.rs:7475-7479, 7523-7536, 7239-7245), whereas dictation reserves a slot on the set-aside
draft (6963-6979). Queue checks the shown turn at 11468-11478 and reads completed chips at 4863 plus recordings at 4927.
That can affect either type on the active draft. It cannot take an upload attached only to a different history entry.
These are separate from Messages-15 l5 and codex-5 l2.

Suggested bucket: other, loss of recovery affordance, no demonstrated loss of audio because host file remains.
Confidence: confirmed by source and test expectations, unresolved product wording.

Possible coverage: Messages-2 displaced history review, R-04EA0, R-27FD6 and R-F8PMQ. Merge with their record if
present.
