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

## Follow-up through f677bd92

Fast interruption can leave a late permission question waiting. A waiting prompt can reach the agent while its
permission question is still open if the asking turn ends first.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### A held prompt can reach the agent before its permission question is answered

Reviewer `send/s2`, log line 54, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1543-1555,1584-1586`

TLDR If a question outlasts the turn that asked it, Farhelm can send the waiting prompt while still asking you what to
allow.

Details acp.rs:1837-1918 retains requests without a turn requirement. The desktop can dispatch while it has not yet
received the question. If the supervisor has already read it, 2168-2189 queues. On the turn answer 1699-1713,1560-1586
removes the turn but leaves permissions and drains. 1544 short-circuits mid_turn_open and releases the first prompt;
also the startup release 1033-49. Tip acp.rs:1633-45,1674-76 unchanged logic. CONTRACT/harness-antigravity.md:230-231
R-7SXR6 “While a permission request is pending, a prompt waits as for any agent.” R-S4ME6 holds pending requests.

possible_cover R-S4ME6 supervisor direct_agent/CONTRACT.md:681-685 only permits a request arriving after the runtime
took a prompt for delivery. Here it knew before taking it. GUI tests in c1beab44c9e1a83ae97bec6c16b327c34be3dd51
crates/gui/farhelm-gui/src/direct_agent/tests.rs:625 a_pending_permission_request_holds_a_prompt_with_no_turn_running
only cover an already informed desktop. Move the permission check outside the turn-present branch, check a queued prompt
through turn completion and release on last answer.

Bucket other.

Confidence confirmed for source event order. No premise that a supported agent regularly leaves a request open after
answering a turn. No permission grant or security bypass asserted. proposed_drop false. Synthesis
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: acp.rs:1927-1939 excludes clear and mismatched conversations, but not a
question surviving its turn. :1789-1803,1650-1676,1633-1645 release even if an answer is outstanding. The old no-turn
bypass already existed at e8c8f0ae711a54939abeca3e16fd4453f046b658^ acp.rs:1470-1476,1498,2078. What changed is the
desktop now sends a mid-turn prompt before it hears of a racing question (view.rs:1369-1377,1407-1437), and the new
R-7SXR6 promise applies.

R-S4ME6 :673-686 applies the exception in the other order. This is an integration gap with a conditional agent sequence,
not an introduced bypass of approval. No other-agent route needed. The answer handler :2336-2348 already rechecks the
queue, so the no-turn case can safely wait there. Other retained. Tip GUI direct_agent/tests.rs:627-647 explicitly notes
“for an agent with no turn open it would forward a prompt rather than hold it”. The test supplies the question before
submission. It leaves the already-in-transit case uncovered. That test comment does not supply a contract exception.

### A permission question can keep a turn waiting after a fast interrupt

Reviewer `send/s26`, log line 84, reviewed `453f7e5eeff9b78ed802ad2599ef2cdb984493b8`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1927-1953,2005-2008,2292-2309`

TLDR Pressing Escape or Ctrl+C immediately after sending can leave the agent waiting for approval. A second interrupt
may be needed. GUI direct_agent/view.rs:1596-1606 now sends before the prompt echo. In acp.rs:2292-2309 the supervisor
sets cancel_sent and cancels only requests it already knows. It can process a question after queuing that cancel even
when the agent asked before receiving it. :1927-1953,2005-2008 admit the new request without checking cancel_sent. The
shipped test fixture demonstrates the dependency in source: crates/farhelm-fixtures/src/fake_acp.rs:570-599,387 waits
for an explicit answer to its permission and consumes session/cancel without ending the wait.
runtime.rs:1298-1301,1522-1526 then reads Waiting and GUI view.rs:1407-1412 holds further prompts. A second press
withdraws the request while the turn is open. If the agent returns cancelled independently, acp.rs:1789-1803,1650-1676
leaves the request pending with no open turn and a second interrupt no longer clears it. Consider immediately answering
questions arriving during cancellation as cancelled when known to belong to that turn, and check both orderings of the
request and the interrupt.

Bucket other, confirmed source sequence with the fixture, vendor ordering and effect not observed. No unauthorized grant
demonstrated.

possible_cover R-HCKBW supervisor direct_agent/CONTRACT.md:631-636 “like the first, it answers as cancelled any
permission request pending then” specifically promises only requests already pending. It does not state why keeping a
cancelled turn waiting is accepted.

R-DBDAA GUI direct_agent/INTERNALS.md:139-141 requires no automatic repeat by the client. This is a cancellation edge,
distinct from s2 sending past an outstanding question. proposed_drop false. The fixture explicitly relies on the
client's cancelled answer (crates/farhelm-fixtures/src/fake_acp.rs:566-569). The new exposure is the early input branch
at GUI view.rs:1603-1604 with sending set and no displayed turn. A later manual Ctrl+C with no draft or selection and an
open turn can take :1584 again.

R-HCKBW :631-636 permits withdrawal on the second press without transmitting a second protocol cancel. The server-side
timing window predates the new desktop branch.
