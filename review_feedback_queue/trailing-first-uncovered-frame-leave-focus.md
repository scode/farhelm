# The first uncovered frame can leave focus on a newly destructive button with the same handle

Reviewed commit: bb561490364455e250e9e4638272cbcdebe9d0de

## TLDR

A change while dismissing an approval warning can leave Enter on an action that now drops unfinished work.

## Details

Review agent-7/l2 at bb561490364455e250e9e4638272cbcdebe9d0de

Paths relative to crates/gui/farhelm-gui/src/. focus.rs:2774–2800 records check_discard using the prior frame. At
1346–1366 only a vanished handle gets checked again. For example, a sessions push dropping the sole asking row before
dismissal is drawn can leave marked Delete for a stopped session holding a draft. session_list/marking.rs:1098–1121
reuses delete_focus even as session_list/bulk.rs:1308–1345 flips discards. Unlike l3, here the new frame is presented
before Enter. session_list/delete.rs:422–436 allows the remaining stopped row without confirmation,
session_list/bulk.rs:1494–1498 runs it. Check the surviving target’s new discard status before retiring CardReturn and
redirect through the safe order (R-EN4P4). Test a pushed removal between warning close and first draw. Synthesis
confirms the scope. b721e68bc is an ancestor of bb561490, not a subsequent fix. layers.rs:1955–1961,2940–2956 sends a
warning over the marked bar with no question or menu through CardWarning. Only the other row drops from the listing. The
stopped direct agent with a substantial prompt stays unchanged, without tabs or other work. session_list/bulk.rs:696–702
checks changed status and unwarned draft only for Start, not Delete. At :1740–1778 and :742–754 an ordinary eligible
Delete reaches session_list/delete.rs:575–601 with only_if_nothing_alive (:514–524). That condition remains true. The
prompt is desktop-local, excluded from unfinished work after proven removal (drafts.rs:1008–1021,1091–1097). This is
lost access, not proof of physical erasure. An exited chat retaining text without any file is covered in
direct_agent/tests.rs:4578–4594. session_list/bulk_tests.rs:295–357 checks each steady state separately. The missing
assertion is that the same Delete handle is no longer focused after the first uncovered frame changes that mark, with no
DELETE on fresh Enter. The neighbor test at layers_tests.rs:5711 removes a different handle before close.

Suggested bucket: highest, immediate deletion can strand a substantial draft on the removed session after a fresh Enter.
Confidence: confirmed by static source inspection only.

Possible coverage: none
