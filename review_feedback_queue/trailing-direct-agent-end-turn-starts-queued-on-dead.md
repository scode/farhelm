# A direct agent exiting mid-turn falsely starts the next queued prompt as an active turn

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

If a directly integrated agent exits, crashes, or is stopped while mid-turn with another prompt queued behind it,
Farhelm pops the queued prompt and records it in the transcript as if it were sent and started a new turn on the
already-dead agent, leaving the exited session stuck with an unfinished active turn.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### AcpDriver::on_end calls end_turn before drop_queued, falsely starting the next queued prompt as an active turn on an already-ended agent

Reviewer record `g13/f9` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:1675 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: high (when an agent exits or is stopped
mid-turn with a prompt queued, the queued prompt is falsely shown as sent and started as an unfinished turn on the dead
session, leaving snapshot.turn permanently Some and violating R-6A50T / R-D4659 / R-0HQSX) Confidence: confirmed

TLDR: If a directly integrated agent exits, crashes, or is stopped while it is mid-turn and another prompt is queued
behind it, Farhelm mistakenly pops the queued prompt and records it in the transcript as if it were sent and started a
new turn on the already-dead agent—leaving the exited session's transcript and snapshot stuck with an unfinished active
turn.

Details:

- In `crates/farhelm-supervisor/src/direct_agent/acp.rs:1670-1691` (`AcpDriver::on_end`):
  ```rust
  if self.state.turn.is_some() {
      out.notice(
          NoticeKind::Error,
          "the agent ended before it finished the turn".to_string(),
      );
      self.end_turn(StopReason::Error, now_ms, out);
  }
  self.drop_queued("the agent ended", out);
  ```
- `end_turn()` (`acp.rs:959-977`) clears `self.state.turn`, emits `TurnFinished`, and then unconditionally calls
  `self.send_queued(now_ms, out)` (`acp.rs:976`).
- Because `self.state.phase` is `Phase::Ready`, `self.state.turn` was just set to `None`, and `self.drop_queued` has not
  run yet, `send_queued` (`acp.rs:949-956`) pops the front prompt from `self.state.queued` and calls
  `self.send_prompt(...)` (`acp.rs:915-947`).
- `send_prompt` then:
  1. Emits `DirectAgentOutput::UserPrompt` and `DirectAgentOutput::TurnStarted` into the ended agent's transcript
     (violating `farhelm-proto/src/direct_agent/CONTRACT.md` R-6A50T: "a prompt's `UserPrompt` comes only when it goes
     to the agent", and `direct_agent/CONTRACT.md` R-D4659: a queued prompt the agent can never take is dropped with a
     warning).
  2. Sets `self.state.turn = Some(Turn { ... })` permanently on the dead driver (with no `TurnFinished` ever emitted),
     so `DriverView.turn` and `DirectAgentSnapshot.turn` remain `Some(ActiveTurn)` on the exited session.
  3. Queues a `session/prompt` outbound message into `out.outbound`, which `Core::end_driver()` (`runtime.rs:607-617`)
     immediately discards with a warning.
- The existing test `the_agent_ending_resolves_everything_it_was_waiting_on` (`acp/tests.rs:1666`) does not queue a
  second prompt before calling `agent.end()`, so it missed this bug.
- Violated rules: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-D4659,
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md` R-6A50T.
- How to verify: in `acp/tests.rs`, start a turn, queue a second prompt with `SendPrompt`, and call `agent.end()`;
  observe `agent.driver.view().turn` is `Some(ActiveTurn { turn: 2, .. })` instead of `None`, `agent.sent` receives a
  new `session/prompt`, and `agent.events` contains `UserPrompt` + `TurnStarted { turn: 2 }`.
- Fix: call `self.drop_queued("the agent ended", out)` BEFORE `self.end_turn(...)` in `AcpDriver::on_end()` (and/or
  separate `finish_turn` from `send_queued` so `on_end` never triggers `send_queued`).

possible_cover: none proposed_drop: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g13/f9` (finding, verified), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 14
