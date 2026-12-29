# An editor Undo can bring back a discarded template’s prompt after permission Undo

Reviewed commit: 9cace0a08e98a78c996992e9d5dabdcb766d206b

## TLDR

After undoing an agent switch, Undo inside the restored prompt can replace it with the other agent’s template text.

## Details

Review composer-5/l5 at 9cace0a08e98a78c996992e9d5dabdcb766d206b

Under crates/gui/farhelm-gui/src, templates/apply.rs:291-305 replaces the prompt and records the pre-batch draft. The
permission banner allows later edits (launcher/escalation_tests.rs:200-207). If the old draft had a hand-edited prompt
and the replacement prompt was edited back to that text, both drafts have the same raw text, display and Edited origin.
launcher/view/escalation.rs:176-187 restores the draft and calls launcher/view.rs:1749-1760.
launcher/view/shown_text.rs:94-107 retains the replacement history because the restored origin is not Loaded and
components/text_input.rs:1189-1195 compares only those three values. The next text Undo can therefore restore the
discarded template baseline, not the previous edit or a fresh history. This also applies to an agent-specific wrapper.
Verify by tracing the loaded baseline identity through the restore. The test at launcher/escalation_tests.rs:165-208
only crosses opposite lock states. Track the field load generation separately from raw equality and reset a displaced
history on banner Undo while preserving unrelated redraws (R-VBMRS, R-2456G, R-YQCPT).

Suggested bucket: other, rare incorrect editor state requiring a subsequent Undo, with the resulting text visible before
submission. Confidence: confirmed by source inspection only.

Possible coverage: none
