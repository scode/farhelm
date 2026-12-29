# Replace snapshots recovery IDs too late, so a warning for a draft can cover a newly refused queued message.

Reviewed commit: 39cbe59946e98904d374f12f26a7e7f58c44392a

## TLDR

A message can fail while the original Replace warning is on screen. If the chat already had a draft, approving YOLO can
discard the new recovery copy without asking again.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review yolo/l1 at `crates/gui/farhelm-gui/src/session_list/replace.rs:476`.

Verified the producer too. crates/farhelm-supervisor/src/direct_agent/codex/input.rs:133 and codex/tests.rs:1730-1769
show rejection of a queued start. runtime.rs:2802-2818,5815-5823 sends its ID to the original viewer, leaving recovery
to that viewer. Successful replacement removes that source (session_list/replace.rs:647-654 under the GUI). Paths
relative to crates/gui/farhelm-gui/src/. direct_agent/outbox.rs:86-100,415-418,685-705 shows a saved waiting prompt is
excluded at first but counts after refusal. direct_agent/view.rs:4160-4162,7581-7603 keeps the return outside an
occupied draft. session_list/replace.rs:207-213,411-427 freezes only whether any loss was warned about. A draft makes
that true. :476 then samples the live IDs after confirmation, including the newly refused message.
drafts.rs:1271-1292,1316-1361 and session_list/replace_yolo.rs:291-315,370-378 therefore accept its ID on retry. This
violates R-WCVME's explicit per-copy rule. The boolean recovery check dates to d4c66c2ea7efafc078eec27413574674aba2314a.
The reviewed commit introduces the late ID snapshot and explicit per-copy promise at session_list/CONTRACT.md:639-644.
direct_agent/tests.rs:1270-1307 confirms the pre- and post-refusal loss predicates in the test source.
direct_agent/tests/undelivered.rs:480-504 covers a return beside an occupied draft.
session_list/lifecycle_tests.rs:2257-2265 immediately confirms and :2310-2349 changes state afterwards, so this interval
goes untested. Freeze the set with the warning, recheck at dispatch and keep that same set for YOLO. Compare
lifecycle_tests.rs:2257-2355, where new copies arrive only after dispatch.

Reviewer priority — highest, a failed message can be the user's only recoverable text. Confidence: confirmed by source
for single Replace. Revision separates the bulk route under yolo/l2. consent/l2 is earlier (loss disappears before the
question opens). drafts/l2 is later (the timeout line disappears on Pin, operations.rs:1382,1473-1494 and
session_list/replace.rs:80-90). Neither resolves this gain while the question is open.

Possible overlap — R-WCVME, R-4B1FS, R-CYFE7.
