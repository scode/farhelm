# Evicting a hidden conversation discards its unanswered Compact warning

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Switching between sessions can leave a user looking at the original command without ever seeing that it might already
have run.

## Details

Review report compact-3/l6 on ce7c5b574033db91dae78725839a75b042344618

All relative paths below are under crates/gui/farhelm-gui/src/. direct_agent/view/compact.rs:218-220 clears the
submission on an unmatched reconnect and stores uncertainty only on the view. direct_agent/view.rs:3891-3919 no longer
protects the set, and 3225-3227,3530-3531 start the next view without that warning. Under R-SXBM3 visiting a sixth chat
drops the unprotected view, even when this response arrived while hidden. The unchanged draft survives.
store/CONTRACT.md:268-270 (R-B403W) names turn, new compaction, conversation or run change as retirement events. None
happened. Trace the unmatched branch in compact_reconnect_matches_the_submission through eviction and return within one
UI session. Store the warning with the full session key and run/conversation in UI-session state, like interrupted
actions, without prolonging the lease.

Suggested bucket: other, incorrect feedback without demonstrated loss of work. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
