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
