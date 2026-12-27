# The free file count in an attachment refusal goes stale when attachments change

For the 32-file limit, keep the refusal and say how many files did not attach. Date the count to the refused drop or
recompute it on removal, completion and failure. Explain how to retry. See
[the reported case](../../review_feedback_queue/attachment-limit-message-goes-stale.md).

See `crates/gui/farhelm-gui/src/direct_agent/view.rs`. From plan `returned-prompt-missing-file-row`.
