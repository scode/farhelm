# Typing then clearing Model can let a pending Antigravity launch proceed after an edit

Reviewed commit: f2fb8ca15d10cf637fbfaafb71ea6431a970858c

## TLDR

With Restart setup still loading, typing in Model and clearing the text can leave the earlier Launch active. Leaving
text there gives a refusal instead of the edit cancellation.

## Details

Review launch-3/l1 at f2fb8ca15d10cf637fbfaafb71ea6431a970858c

Source only. Antigravity TUI offers Model (R-EJJFQ). Follow view.rs:1121 into view/model_field.rs:503-517 under
crates/gui/farhelm-gui/src/launcher. Typing calls drop_waiting_templates, which returns at view.rs:1452 unless a
template is queued. It never reaches changed at 1423. Backspacing to empty clears typed and error, so model_pending
(model_field.rs:269-275) no longer blocks refusal (view.rs:1897). With setup enabled and destination unchanged,
view/hook_question.rs:385-420 then launches the original selection. R-P8CTX requires an edit to cancel and say so.
Cancel the pending press on model input after the unchanged-text guard, even without waiting templates. Check both
retained and cleared text with delayed setup. Synthesis clarification: model_field.rs:497-510 distinguishes genuine
typing from unchanged text. R-4VP47 (CONTRACT/templates.md:258-264) and view.rs:1536-1544 preserve repeated template
composition, which is distinct from typing after Launch. Keep the unchanged-text guard and the queued-template
cancellation message. The setup test an_edit_while_the_setup_setting_is_read_cancels_the_launch edits the name, while
typing_a_model_drops_a_waiting_template has a nonempty queue. Neither reaches the empty-queue branch with a model edit.

Suggested bucket: other. Narrow timing and original launch still matches the original consent. Confidence: confirmed by
source.

Possible coverage: R-BFTM7 distinguishes typed text from committed model, but does not except edits from R-P8CTX.
