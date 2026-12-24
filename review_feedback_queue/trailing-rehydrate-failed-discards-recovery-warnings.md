# Rehydrate::Failed discards recovery warnings added during a session/load reconnect

Reviewed commit: fd420b4433d26e7b688db05d842c1979532731c4

## TLDR

If the supervisor loses its connection to an agent host while `session/load` is replaying after losing an uncheckpointed
prompt or retraction, and `session/load` then fails, the lost-input warning is wiped from the transcript.

## Details

Bucket: `other`. From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Core::apply restores set_aside on Rehydrate::Failed without re-emitting repeat_recovery_warnings

Reviewer record `supervisor-queue-proto-core/f2` (finding, log line 3); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1581`.

- Reviewed commit: `fd420b4433d26e7b688db05d842c1979532731c4` (exposed by `e763e73314dfed3b34be1545661db6afd67e1127`
  sending prompts and retractions straight to the supervisor while starting)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1553-1561`, `Rehydrate::Begin` moves the carried transcript
into `self.set_aside` and replaces `self.transcript` with the new run's checkout notices while `session/load` replays.
If the supervisor loses its connection to the agent host during that replay (after a user queued or retracted a prompt
while starting, which `#5607` sends directly to the supervisor) and reconnects, `serve` (`runtime.rs:3551`) calls
`core.warn_about_lost_input(old)` (`runtime.rs:1359-1395`), appending each lost-input warning notice to
`self.transcript` (the replay transcript, not `self.set_aside`) and saving them in `self.repeat_recovery_warnings`.

If `session/load` then fails (error response, output gap, or agent exit calling `abandon_load` -> `Rehydrate::Failed`),
`Core::apply` (`runtime.rs:1581-1585`) restores `self.transcript = kept` from `self.set_aside.take()`, discarding
everything in `self.transcript` including those recovery warnings, and never re-emits `self.repeat_recovery_warnings`
(unlike `fresh_transcript` at `runtime.rs:1532-1534`). Because a lost queued prompt is absent from the restored
checkpoint's queue, `fail()`/`drop_queued()` does not name it either, leaving the user with no warning that the prompt
was lost (violating `R-650Q4`).

How to verify: inspect `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1359-1395, 1523-1590, 3548-3553`, or add a
unit test in `runtime/tests.rs` that checkpoints mid-`session/load`, queues a prompt without a checkpoint, calls
`warn_about_lost_input(&old)` on the restored `Core`, then fails `session/load` (`Rehydrate::Failed`) and checks whether
the lost-prompt warning survives in the transcript.

Fix: in the `Some(Rehydrate::Failed)` arm of `Core::apply` (`runtime.rs:1581-1585`), re-emit
`std::mem::take(&mut self.repeat_recovery_warnings)` after restoring `self.transcript = kept`, matching
`fresh_transcript`.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `supervisor-queue-proto-core/f2` (finding), group `supervisor-queue-proto-core`, findings log line 3

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-runtime-3/f2`, `sup-direct-runtime-1/l6`. Bucket raised from `other`
to `high`: The lost warning is the only sign that a typed prompt is gone, as in
trailing-reopened-runtime-lost-prompt-unwarned.md (`high`). The existing file is in `other`, and the sequence is narrow
(a lost connection, then a failed load), so triage may keep `other`.

Still present at `4e37eb7dfda23b360aa77897bab84c00336c7631` (from reading the source; the Failed arm is at
`direct_agent/runtime.rs:1849-1853`). Two reviewers reported it again and add:

- `Core::notice` copies only checkout notices into `set_aside` (`runtime.rs:1989-2008`), so any other warning given
  during the replay is discarded as well, not only the ones in `repeat_recovery_warnings`. The fix should re-issue those
  too, or copy warnings into `set_aside` as checkout notices are.
- The failed load also resets the viewers, so a viewer that had seen the warning attaches again to a transcript without
  it.
- R-650Q4 lists when these warnings are lost: the connection lost again, or a supervisor restart, before a checkpoint
  holds them. A failed load is not on that list, and the rule should say what happens then.
- The nearest test, `a_checkout_notice_during_a_load_survives_the_load_failing` (`runtime/tests.rs:1938`), covers only
  checkout notices.
- One reviewer suggested high, because the warning is the only sign that a typed prompt is gone.
