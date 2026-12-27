# Discard leaves a retry message for an edit that no longer exists

Clear the busy line on Discard for notification alerts, global and host checkout fields and the Tensorlake key. Keep an
earlier checkout refusal distinct (R-8YPQ2). See
[the original finding](../../review_feedback_queue/discard-keeps-already-saving-line.md).

See `crates/gui/farhelm-gui/src/settings/editing.rs`. From plan `settings-pages-keep-edits`.
