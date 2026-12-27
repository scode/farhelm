# A refused New group loses the marked sessions even though none moved

Consider clearing marks only once creation succeeds. Check cancellation after a name clash and retry with another name.
Keep the separate multi-write Move, Mute and Pin decision in
[the broader finding](../../review_feedback_queue/small-marked-actions-clear-the-marks.md). Recheck R-EG5RF before
changing dispatch.

See `crates/gui/farhelm-gui/src/session_list/rename.rs`. From plan `replies-match-session-changes`.
