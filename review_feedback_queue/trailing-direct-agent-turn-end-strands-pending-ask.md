# Ending a direct-agent turn leaves pending permission requests stuck in Waiting with no way to cancel

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

A direct-agent session can get stuck showing Waiting with a stale permission prompt after a turn ends (for example when
you press Escape right as the agent asks for permission, or when the agent times out a permission request and finishes
the turn). Escape no longer clears the prompt once the turn is over, waiting status and alerts stay active, and agent
prompt deliveries are refused until you click one of the stale options.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Ending a turn leaves pending permission requests stuck in Waiting with no way to cancel

Reviewer record `g13/l1` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:959 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: high Confidence: confirmed

TLDR: A direct-agent session can get stuck showing Waiting with a stale permission prompt after a turn ends (for
example, when the user presses Esc right as the agent asks for permission, or when an agent times out/aborts a
permission request and finishes the turn). Pressing Esc cannot clear the prompt because the turn is already over,
waiting alerts/status stay active, and other agents' prompt deliveries are refused until the user clicks one of the
stale options.

Details:

- `crates/farhelm-supervisor/src/direct_agent/acp.rs:959-977` (`AcpDriver::end_turn`): when a turn ends (`Call::Prompt`
  returns `Ok` or `Err`), `end_turn` clears `self.state.turn`, cancels `self.state.open_tools`, emits `TurnFinished`,
  and starts the next queued prompt (`send_queued`), but never withdraws or clears `self.state.permissions`.
- `crates/farhelm-supervisor/src/direct_agent/acp.rs:1209-1231` (`AcpDriver::on_request`): when
  `session/request_permission` arrives while `self.state.turn.as_ref().is_some_and(|t| t.cancel_sent)` (the user already
  cancelled the turn and `session/cancel` is in flight), `on_request` still accepts the request into
  `self.state.permissions` instead of cancelling it immediately.
- Concrete failure route with a compliant ACP agent: (1) User triggers `CancelTurn` (`acp.rs:1557-1573`), which sets
  `turn.cancel_sent = true`, sends `session/cancel`, and withdraws already-known permissions. (2) A
  `session/request_permission` that the agent already wrote to stdout before receiving `session/cancel` arrives at
  `on_request` and is pushed onto `self.state.permissions`. (3) The agent receives `session/cancel`, aborts the tool
  call, and replies to `session/prompt` with `stopReason: "cancelled"`. (4) `end_turn` clears `self.state.turn` without
  touching `self.state.permissions`. (5) `runtime.rs:1007,1194-1195` derives `SessionStatus::Waiting` from
  `!view.pending_permissions.is_empty()` regardless of `turn`, so the session stays `Waiting` forever; `CancelTurn`
  (`acp.rs:1558`) is a no-op once `self.state.turn` is `None`; and `PromptSession` is refused while Waiting (R-D4659).
  The same stuck state also occurs if an agent times out or internally aborts a permission request and finishes
  `session/prompt`.
- Violated rules: `CONTRACT/harness-antigravity.md` R-CGZ9J (reports Waiting exactly while the agent asks a permission
  question), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-N0Z5E (Idle between turns) and R-D4659.
- How to verify: add a scripted transcript test in `acp/tests.rs` where `CancelTurn` is sent, an in-flight
  `session/request_permission` arrives, and then `session/prompt` replies `cancelled`; observe
  `view().pending_permissions` remains non-empty and `CancelTurn` does not clear it.
- Fix: (1) In `on_request`, if `self.state.turn.as_ref().is_some_and(|t| t.cancel_sent)`, cancel the permission request
  immediately (`cancel_permission`). (2) In `end_turn`, withdraw any remaining `self.state.permissions` (emitting
  `PermissionResolved { outcome: Cancelled }`, and answering cancelled if the agent could still be waiting, or
  `answer = false` if the turn reply guarantees it abandoned them).

possible_cover: none proposed_drop: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g13/l1` (finding, verified), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 6
