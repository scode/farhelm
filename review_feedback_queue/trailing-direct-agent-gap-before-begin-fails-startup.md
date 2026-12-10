# Heavy pre-protocol startup output exceeding the journal cap permanently fails or wedges a direct-agent session

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

If launch preparation (such as a noisy managed-checkout clone or post-clone command) overflows the agent host's journal
cap before the runtime catches up and starts the agent protocol, the session permanently fails before the handshake is
even sent — and the runtime's line skipper would also silently discard the agent's first handshake reply.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### AcpDriver::on_gap fails the session during Phase::NotStarted before initialize has ever been sent

Reviewer record `g13/f8` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:1644 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: other (rare failure during heavy
pre-protocol startup output such as a noisy managed-checkout clone/post-clone command) Confidence: confirmed

TLDR: If a newly launched directly integrated agent's startup shell or managed-checkout preparation overflows the host's
32 MiB output journal before the supervisor finishes its initial journal catch-up (before the ACP handshake has even
started), Farhelm permanently fails the session instead of starting the protocol once caught up.

Details:

- In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1902-1909`, a fresh runtime replays the host's journal tail
  BEFORE calling `core.begin()` (so `driver.phase()` is `DriverPhase::NotStarted` during initial catch-up). Because the
  agent host's journal is shared by stdout and stderr (`crates/agent-host/CONTRACT.md` R-02TNB), noisy pre-agent output
  (e.g. a large managed-checkout clone or post-clone command whose output `agent-stdio` routes to stderr per R-HRGEV)
  before first connect or across a supervisor restart before `begin()` is checkpointed can cause the host to trim the
  journal and emit `AgentEvent::Gap` while the driver is still in `Phase::NotStarted`.
- In `crates/farhelm-supervisor/src/direct_agent/acp.rs:1644-1657` (`AcpDriver::on_gap`):
  ```rust
  match self.state.phase {
      Phase::Ready => {}
      Phase::Failed { .. } => return,
      _ => {
          self.fail(
              "the agent's output was lost while its session was starting".to_string(),
              out,
          );
          return;
      }
  }
  ```
  `Phase::NotStarted` falls into the `_` arm and transitions to `Phase::Failed`, even though `begin()` has never sent
  `initialize` and no protocol output could have been lost. Once `Phase::Failed` is set, `Core::begin()`
  (`runtime.rs:400`) sees `phase != DriverPhase::NotStarted` and never starts the handshake, permanently failing the
  launch.
- How to verify: in `acp/tests.rs`, call `agent.gap()` before `agent.begin()`, then call `agent.begin()`, and observe
  `driver.view().phase` is `DriverPhase::Failed` and `initialize` is never sent.
- Fix: treat `Phase::NotStarted` as a no-op in `AcpDriver::on_gap`
  (`Phase::NotStarted | Phase::Failed { .. } => return`), failing on a gap only for
  `Phase::Initializing | Phase::Opening | Phase::Configuring` where a startup RPC is actually in flight.

possible_cover: none proposed_drop: none

### Core::on_gap before core.begin() (DriverPhase::NotStarted) fails the session via driver.on_gap and sets stdout.skipping=true, eating the initialize response

Reviewer record `g14/f7` (finding); location: crates/farhelm-supervisor/src/direct_agent/runtime.rs:482-501,1905-1909;
crates/farhelm-supervisor/src/direct_agent/acp.rs:1644-1655 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: If launch preparation (such as a managed checkout clone or post-clone command) prints more than the host's
journal cap to stderr before the runtime catches up and starts the agent protocol, the session permanently fails before
the agent handshake is even sent—and even if the driver ignored that gap, the runtime's line skipper would silently
discard the agent's first handshake reply and wedge startup. **Details**:

- `serve()` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1902-1909`) deliberately waits until
  `caught_up(shared, &info)` (`core.offset() >= info.end`) before calling `core.begin(now_ms())` so the `initialize`
  request follows launch output.
- If launch preparation (e.g., `git clone` or a post-clone build script, whose stdout is isolated from the agent's
  protocol pipe by `protocol_stdio_command`) writes more than `journal_cap` (16 MiB) to stderr before the runtime
  connects or catches up, `agent-host` trims the journal and emits `AgentEvent::Gap { from: 0, to }` ahead of
  `info.end`.
- `on_event` routes `Gap` to `Core::on_gap` (`runtime.rs:482-501`) while
  `self.driver.phase() == DriverPhase::NotStarted` (before `core.begin()` has ever run), causing two coupled failures:
  1. `Core::on_gap` (`runtime.rs:499`) calls `self.driver.on_gap(now_ms, &mut out)`. `AcpDriver::on_gap`
     (`acp.rs:1644-1655`) matches `Phase::Ready => {}`, `Phase::Failed { .. } => return`, and
     `_ => self.fail("the agent's output was lost while its session was starting", out)`. Because `Phase::NotStarted`
     hits `_`, the session permanently transitions to `Failed`, and when `caught_up` subsequently triggers
     `core.begin()` (`runtime.rs:402-406`), `self.driver.phase() == DriverPhase::NotStarted` is false so `initialize` is
     never sent.
  2. `Core::on_gap` (`runtime.rs:489-492`) unconditionally sets
     `self.stdout = Lines { partial: Vec::new(), skipping: true }`. Even if `AcpDriver::on_gap` were fixed to ignore
     `Phase::NotStarted`, `self.stdout.skipping = true` remains set when `core.begin()` sends `initialize`; because no
     stdout bytes were written during checkout prep, the very next `\n` on stdout is the agent's `initialize` response,
     which `Lines::feed` (`runtime.rs:180-182`) silently discards, leaving startup wedged forever in `Starting`.
- Violated contracts: `CONTRACT/direct-agents.md` R-VVYHG (output past journal bound shows an output-gap notice; it
  should not abort a session whose protocol has not even started),
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-A6JEC.
- How to verify: Create a fresh `Core` (`DriverPhase::NotStarted`), call `core.on_gap(0, 100, 1)`, then `core.begin(2)`;
  `core.status().phase` is already `DriverPhase::Failed(...)` and `core.begin(2)` sends nothing (and
  `core.stdout.skipping` is `true`).
- Fix: In `Core::on_gap`, when `self.driver.phase() == DriverPhase::NotStarted`, do not call `self.driver.on_gap` and do
  not set `self.stdout.skipping = true` (only reset `stderr` to `skipping = true` and emit `OutputGap`); also explicitly
  handle `Phase::NotStarted => return` in `AcpDriver::on_gap`. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g13/f8` (finding, duplicate), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 13
- `g14/f7` (finding, verified), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 23
