# The interrupted-load test stops before its final Restart can dispatch the held prompt it claims is never resent

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The regression test could miss a duplicate submission when history finishes loading on the final Restart.

## Details

Review report restart-history-1/f1 on a59e25757828a662fd62b7725a6dad0fb6aaf630

crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:17224-17229 says neither attempt resends the waiting prompt.
Lines 17260-17271 finish the resume, then check only that the next load starts and the undelivered copy survives.
check_restart_opening at 17042-17055 acknowledges the opening requests but never supplies a load reply. A prompt also
queued for dispatch at readiness could pass. Compare empty_history_is_reported_before_a_held_prompt at 17169-17190.
Complete the last load, assert Ready and no queued prompt or new prompt intent, and recheck the undelivered copy.

Suggested bucket: other. Coverage gap only, no evidence of actual duplicate submission.

Confidence: confirmed from test source only.

Possible cover: none

Proposed drop: none
