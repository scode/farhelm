# Question dock adds stale pending counts to Not connected and Connecting

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A stopped connection can still claim several requests are waiting.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-3/l3` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:8253`.

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202` (later questions integration).

crates/gui/farhelm-gui/src/direct_agent/view.rs:3761-3795 keeps the transcript on stream failure, :8347-8360 returns a
count-free state as R-F20D9 requires but :8253-8266 appends the transcript count unconditionally to display and
accessible name. transcript.rs:1803-1804 sums both queues. Trace a stalled stream with two pending forms, unlike
tests/pinned_time.rs:559 which has none. Derive count only for a live waiting state.

Suggested bucket: other, misleading status.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.

### questions-4/l10 — Disconnected activity line still reports stale waiting counts

`crates/gui/farhelm-gui/src/direct_agent/view.rs:8253`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

A stopped stream can say “Not connected · 2 waiting” although the app no longer knows how many questions are pending.

Source confirms the count is unconditional. crates/gui/farhelm-gui/src/direct_agent/view.rs:8347-8361 returns a
state-only line on stream failure, but :8253-8266 rebuilds the waiting suffix from retained transcript data for painted
and spoken text at :10229. Compare a connection lost while two questions wait with CONTRACT.md:614-615 (R-F20D9). Build
the count only in the waiting branch of activity_state.

Suggested bucket: other, stale status.

Confidence: confirmed.

Possible cover: none

Proposed drop: none

Synthesis: Duplicate work-3/l3. Also applies during Connecting. view.rs:3766-3796 retains pending state, :8349-8352
chooses Connecting, transcript.rs:1803-1804 still counts both queues. Gate both visual and accessible counts.
