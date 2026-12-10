# Direct-agent core has three edge-case bugs around closed stdout, duplicate modes, and post-exit descendant output

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

In the direct-agent runtime core: an idle agent closing stdout without exiting can overwrite a startup or Restart
failure message; duplicate mode IDs can push a trimmed snapshot past the 1 MiB stream bound; and descendant processes
writing to stdout after the agent exits keep feeding the ACP driver and advancing the session's activity timestamp.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### Core::settle_closed_output overwrites a DriverPhase::Failed startup/Restart error when the idle agent closes stdout without exiting

Reviewer record `g14/f4` (finding); location: crates/farhelm-supervisor/src/direct_agent/runtime.rs:576-590,992-1015
(commit e527fe255).

Revised to use exact repo file line numbers (previous record used patch line offsets).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If a failed Restart or failed Guarded start leaves its agent process running and that process closes stdout
without exiting for five seconds, Farhelm replaces the session's failure message (including the conversation ID and
recovery instructions) with a generic "the agent closed its output while still running" error. **Details**:

- When a Restart cannot continue its conversation (R-A6JEC) or a Guarded launch cannot apply its asking mode (R-3CZP5),
  `AcpDriver::fail` stores the failure reason in `DriverPhase::Failed(detail)` while `Core::error` remains `None`, and
  the agent process is left running until Stop/Restart/Replace/Delete.
- `Core::status()` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:997-1004`) prefers `self.error` over
  `DriverPhase::Failed(detail)`.
- `Core::on_exited()` (`runtime.rs:521-530`) explicitly checks `self.driver.phase()` so an already-`Failed` run keeps
  its failure reason and does not set `self.error`.
- However, `Core::settle_closed_output()` (`runtime.rs:576-590`) only checks
  `if !self.stdout_closed || self.exit.is_some() || self.error.is_some()`, omitting a check for
  `matches!(self.driver.phase(), DriverPhase::Failed(_))`.
- Concrete failure route: After a failed Restart or failed Guarded start, if the still-running agent closes stdout
  (e.g., its protocol loop exits while a subprocess or background task keeps the process alive for >5 seconds),
  `settle_closed_output` sets `self.error = Some("the agent closed its output while still running")`, masking
  `DriverPhase::Failed(detail)` in `Core::status()` and losing the conversation ID / Guarded refusal message.
- Violated contracts: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-A6JEC (failed Restart keeps showing its
  error naming the conversation) and R-N0Z5E (a failed start keeps its failure report).
- How to verify: Drive a `Core` into `DriverPhase::Failed` (e.g., failed Restart), call
  `core.on_stream_closed(Stream::Stdout, 10)` and `core.settle_closed_output(10 + CLOSED_OUTPUT_GRACE_MS)`;
  `core.status().error` changes from `"Restart could not continue conversation ..."` to
  `"the agent closed its output while still running"`.
- Fix: Return early from `Core::settle_closed_output()` (and `Core::closed_output_grace_left()`) when
  `matches!(self.driver.phase(), DriverPhase::Failed(_))`. **possible_cover**: none **proposed_drop**: none

### transcript::snapshot assumes retaining current_mode leaves at most one ModeInfo, but duplicate mode IDs can push snapshots past the 1 MiB stream bound

Reviewer record `g14/f5` (finding); location: crates/farhelm-supervisor/src/direct_agent/transcript.rs:398-425;
crates/farhelm-supervisor/src/direct_agent/acp.rs:884-901 (commit e527fe255).

Revised to use exact repo file line numbers (previous record used patch line offsets).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If an agent advertises duplicate entries for its current mode with large labels while pending permissions or
queued prompts are also large, catch-up snapshots can exceed the 1 MiB message limit and cause every viewer attach to
fail. **Details**:

- In `crates/farhelm-supervisor/src/direct_agent/transcript.rs:390-423`, `snapshot()` guarantees the encoded
  `DirectAgentSnapshot` fits `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` (1 MiB) by relying on
  `state.meta.modes.retain(|mode| Some(&mode.id) == current.as_ref())` leaving "one mode's fields at most
  `MAX_KEPT_LABEL` and `DIRECT_AGENT_MAX_ID_BYTES` bytes before escaping".
- However, `AcpDriver::set_modes()` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:884-901`) does not deduplicate
  `availableModes` by `id`, and `snapshot()` retains **all** matching entries without truncating to 1.
- Concrete route: An agent advertising 64 `availableModes` all with `id == currentModeId` and 1 KiB escape-heavy
  `name` + `description` produces ~800 KiB for `state.meta.modes` after `retain()`. Combined with
  `MAX_PENDING_PERMISSION_BYTES` (256 KiB) and `MAX_QUEUED_PROMPT_BYTES` (128 KiB), `DirectAgentSnapshot` encodes to
  ~1.18 MiB > `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` (1 MiB), causing `DirectAgentOutput::encode()` in `DirectSender::send`
  (`service/direct_stream.rs:176`) to fail with `DirectAgentError::TooLarge` on every attach.
- Violated contracts: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-ZE9PQ ("The snapshot must fit the
  stream's bound with room for recent transcript"), `crates/farhelm-proto/src/direct_agent/CONTRACT.md` R-7KWMV.
- How to verify: In `transcript.rs::the_largest_session_state_still_fits_a_snapshot`, give all 64 `modes` the same `id`
  (`current_mode`); `snapshot.encode()` returns `Err(DirectAgentError::TooLarge { .. })`.
- Fix: Truncate `state.meta.modes` to at most 1 entry after `retain(...)` in `transcript::snapshot()` (and optionally
  deduplicate `availableModes` by `id` in `AcpDriver::set_modes()`). **possible_cover**: none **proposed_drop**: none

### Core::on_output and on_gap keep processing descendant stdout through AcpDriver and advancing last_activity_ms after the agent has exited

Reviewer record `g14/f9` (finding); location: crates/farhelm-supervisor/src/direct_agent/runtime.rs:410-453 (commit
e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: When a direct agent exits cleanly while a spawned descendant still holds stdout open (explicitly expected by
`crates/agent-host/CONTRACT.md` R-W8GJX), the runtime continues feeding post-exit stdout lines into `AcpDriver` and
updating `last_activity_ms`. As a result, a long-exited session keeps bumping its published last-activity timestamp,
appends post-exit warning notices to its transcript, and—if the descendant writes JSON-RPC—mutates the exited session's
transcript, latches YOLO, adds unanswerable permission prompts to snapshots, and queues outbound intents to the dead
agent's stdin. **Details**:

- Per `crates/agent-host/CONTRACT.md` R-W8GJX, when the direct child exits, the agent host drains already-available pipe
  bytes, journals the exit record, and continues journaling any later output from descendants that inherited
  stdout/stderr.
- When `Core::on_exited` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:504-540`) runs, it sets
  `self.exit = Some(exit)`, calls `self.end_driver(now_ms)`, and emits `DirectAgentOutput::Exited`. However,
  `AcpDriver::on_end` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:1670-1691`) leaves `self.state.phase` as
  `Phase::Ready` for any agent that opened before exiting (`acp.rs:1686`).
- `Core::on_output` (`runtime.rs:410-453`), `Core::on_stdout_line` (`runtime.rs:445-453`), `Core::on_stream_closed`
  (`runtime.rs:543-558`), and `Core::on_gap` (`runtime.rs:482-501`) never check `self.exit.is_some()` (unlike
  `Core::begin` and `Core::on_input`, which check `self.ended()` at `runtime.rs:394-396,400,654`).
- Consequently, any stdout bytes arriving after `on_exited`:
  1. Advance `self.last_activity_ms = self.last_activity_ms.max(now_ms)` (`runtime.rs:449`).
     `service/ticker.rs:1198-1213` reads `core.last_activity_ms` without checking `core.exit` and promotes it via
     `held_activity_at` to `publish_activity` (`service/ticker.rs:1815-1836`), repeatedly updating and persisting
     `last_activity_at` for an exited session.
  2. Emit overlong-line warnings (`runtime.rs:423-431`) or non-JSON noise warnings (`AcpDriver::on_line`) into the
     transcript after `DirectAgentOutput::Exited`.
  3. If a descendant writes JSON-RPC to the inherited stdout pipe, `AcpDriver::on_line` still handles it in
     `Phase::Ready`: emitting transcript events after `Exited`, appending `pending_permissions` to `snapshot()` (which
     viewers cannot answer because `Core::on_input` refuses with `"the agent is no longer running"`), setting
     `yolo_latched = true` on `current_mode_update`, and queuing `Effects::send` intents (`runtime.rs:812-824`) that
     `flush()` checkpoints and writes to the host's stdin pipe.
  4. Similarly, if descendant output causes journal eviction while disconnected, `Core::on_gap` emits `OutputGap` and
     calls `driver.on_gap` on the already-exited session.
- Note that `Stream::Stderr` in `Core::on_output` is intentionally still buffered into `stderr_tail` after exit
  (`runtime.rs:994-997`) so late stderr lines can populate the error excerpt for an exit/failed start; only post-exit
  stdout protocol handling (and `on_gap` driver/transcript mutation) should stop once `self.exit.is_some()`.
- **Verification**: Source inspection of `runtime.rs:394-396,410-453,482-540,543-558`, `acp.rs:1670-1691`,
  `service/ticker.rs:1198-1213,1815-1836`, and `crates/agent-host/CONTRACT.md` R-W8GJX.
- **Fix**: In `Core::on_output` (`Stream::Stdout`), `Core::on_stream_closed` (`Stream::Stdout`), and `Core::on_gap`,
  still advance `self.offset` (and reset line buffers on gap / mark `stdout_closed` on stream close) so host offsets
  stay monotonic and checkpoints advance, but skip `on_stdout_line`, overlong stdout notices, `OutputGap` emission, and
  `driver.on_gap` whenever `self.exit.is_some()`. (Keep `Stream::Stderr` updating `stderr_tail` while suppressing
  startup notices once `self.exit.is_some()`.) **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g14/f4` (finding, verified), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 18
- `g14/f5` (finding, verified), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 19
- `g14/f9` (finding, verified), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 25
