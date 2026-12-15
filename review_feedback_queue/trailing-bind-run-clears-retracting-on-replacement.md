# bind_run silently clears a cut-off retraction on a replacement run

Reviewed commit: e763e73314dfed3b34be1545661db6afd67e1127

## TLDR

If you press Escape to take back a queued prompt, the host removes it from the queue, the connection drops before the
confirmation reaches the desktop app, and the agent restarts before reconnect, the retracted prompt disappears with no
note, no editor restore, and no prompt-history entry.

## Details

Bucket: `other`. From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### DirectAgentView::bind_run unconditionally sets self.retracting = None on replacement runs

Reviewer record `gui-direct-agent-tests/f5` (finding, log line 5), corroborated by `gui-direct-agent-view` Turn 2
synthesis; location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:2059`.

- Reviewed commit: `e763e73314dfed3b34be1545661db6afd67e1127` (present at `fd420b4433d26e7b688db05d842c1979532731c4`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/gui/farhelm-gui/src/direct_agent/view.rs:2059`, when a reattach snapshot names a replacement run
(`same == false`), `DirectAgentView::bind_run` unconditionally clears `self.retracting = None;` before `settle_stale()`
runs. The comment at `view.rs:2045-2046` assumes the old run still held the prompt so Restart will name it in the new
run's transcript (`R-ACCKR`).

However, if `RetractQueued { id }` reached the supervisor and removed the prompt from run 1's queue before the stream
dropped (losing only the `QueueUpdated { retracted: Some(id) }` confirmation), run 1 no longer held that prompt when
Restart occurred, so the supervisor emits no dropped-prompt warning in run 2's transcript. Because `bind_run()` discards
`self.retracting` without naming it (`Unsent::Replaced` or `Unsent::Named`) or pushing it to `self.cleared`, the
retracted prompt vanishes from the editor, prompt history, transcript, and notes alike. There is also no test in
`crates/gui/farhelm-gui/src/direct_agent/tests.rs` covering a cut-off retraction meeting a replacement run's snapshot.

How to verify: inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:2045-2065`, or add a GPUI test with a pending
`self.retracting` that reconnects to a replacement run's snapshot carrying no Restart warning for that prompt.

Fix: when `bind_run()` discards a stale `retracting` prompt that is not present in the replacement snapshot's transcript
(or already named by a Restart warning), preserve it in `self.cleared` and/or name it via `Unsent::Replaced`, and add a
regression test in `direct_agent/tests.rs`.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-direct-agent-tests/f5` (finding), group `gui-direct-agent-tests`, findings log line 5
