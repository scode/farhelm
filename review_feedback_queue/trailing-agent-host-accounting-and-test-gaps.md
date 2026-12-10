# Agent-host input cost constant still uses terminal-host's smaller segment size, plus four agent-host test gaps

Reviewed commit: 2a803019f2f7b1f9067bcf9778aa31e8f8b03ab6

## TLDR

In `agent-host`, `INPUT_COST` accounting still assumes terminal-host's 32-byte input segment instead of agent-host's
48-byte segment, slightly under-accounting buffered input memory. In addition, four agent-host test gaps/bugs leave
oversized checkpoints, simultaneous checkpoint rejections, `pre_exec` fd-7 clobbering of Rust's exec-error pipe, and
independent per-pipe `StreamClosed` records under-verified.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### INPUT_COST accounting in tunables.rs and INTERNALS.md R-WK4CM still assumes terminal-host's 32-byte InputSegment instead of agent-host's 48-byte InputSegment

Reviewer record `g07/f1` (finding); location: crates/agent-host/src/tunables.rs:31-39 (commit 2a803019f).

Revised to pinpoint exact file line numbers.

- **Reviewed commit**: 2a803019f2f7b1f9067bcf9778aa31e8f8b03ab6
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: No user-visible failure or unbounded growth; the documentation and internal spec for `INPUT_COST` understate
  per-segment pending-input memory (claiming 32-byte entries and < 1.5x budget when actual `InputSegment` is 48 bytes
  and up to ~2x budget).
- **Details**:
  - `crates/agent-host/src/host.rs:141-150` defines `InputSegment` with four fields: `data: Vec<u8>` (24 bytes),
    `written: usize` (8 bytes), `end: u64` (8 bytes), and `connection: u64` (8 bytes) ->
    `size_of::<InputSegment>() == 48` bytes on 64-bit platforms.
  - `crates/agent-host/src/tunables.rs:31-39` (and `crates/agent-host/INTERNALS.md:106-108`, R-WK4CM) still states the
    numbers copied from `terminal-host` (whose `InputSegment` has only `data` and `written`, 32 bytes): "Holding one
    really costs a queue entry of 32 bytes, up to as much again in room the queue's storage keeps to grow into, and the
    allocator's header and rounding on its data: between about 64 and 96 bytes. So pending input takes less than one and
    a half times the bound however small the `Input`s are" and "At the values above, pending input takes less than one
    and a half times its budget."
  - With 48-byte entries, up to 2x `VecDeque` growth slack (96 bytes), plus 16-32 bytes allocator overhead for a 1-byte
    `Vec<u8>`, each pending 1-byte `Input` costs ~112-128 bytes against a charge of `1 + 64 = 65` bytes (~1.7x-2.0x of
    `MAX_PENDING_INPUT`, ~3.5-4.0 MiB rather than < 3 MiB).
  - Note: memory remains strictly bounded within a small multiple of the budget, so `CONTRACT.md` R-44FSA is still
    satisfied; only `crates/agent-host/INTERNALS.md` R-WK4CM and `crates/agent-host/src/tunables.rs` are inaccurate.
  - Fix: either update the doc comment in `crates/agent-host/src/tunables.rs` and `crates/agent-host/INTERNALS.md`
    R-WK4CM to reflect the 48-byte `InputSegment` (~2x bound), or raise `INPUT_COST` (e.g. to 96) if the < 1.5x ratio is
    desired.
- **possible_cover**: none
- **proposed_drop**: none

### No codec or host test exercises a Checkpoint frame with blob > MAX_CHECKPOINT (up to MAX_FRAME) returning CheckpointRejected::TooLarge without closing the connection

Reviewer record `g07/f2` (finding); location: crates/agent-host/src/host.rs:950-956, 1828-1836 (commit 2a803019f).

- **Reviewed commit**: 2a803019f2f7b1f9067bcf9778aa31e8f8b03ab6
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: Production code handles an oversized `Checkpoint` (between `MAX_CHECKPOINT + 1` and `MAX_FRAME`) correctly
  by returning `CheckpointRejected::TooLarge` and keeping the connection open, but no codec or host-loop test exercises
  this wire exception; a future regression changing the `Checkpoint` decoder ceiling to `MAX_CHECKPOINT` would silently
  turn rejection into a connection-closing `Malformed` error without breaking any test.
- **Details**:
  - `crates/agent-host/CONTRACT.md` R-7ZG3F (`CONTRACT.md:445-446`) and R-WBBN6 (`CONTRACT.md:530-531`) explicitly
    promise that a `Checkpoint` blob larger than `MAX_CHECKPOINT` (16 MiB) up to what `MAX_FRAME` (16 MiB + 64 KiB)
    holds is **not** malformed: it decodes and is rejected by the journal with
    `CheckpointRejected { reason: TooLarge (1) }`, keeping the connection open.
  - Production code currently satisfies this: `host.rs:76` sets `RECEIVE_LIMIT = MAX_FRAME + 4`, `protocol.rs:768-771`
    decodes `ClientMessage::Checkpoint` with `r.bytes(MAX_FRAME)?`, and `host.rs:950-956` passes it to
    `journal.accept_checkpoint` (`journal.rs:279-280`) and queues `HostMessage::CheckpointRejected` without calling
    `refuse_client`.
  - However, no test in `crates/agent-host` verifies the wire/host path for `MAX_CHECKPOINT + 1`:
    - `crates/agent-host/tests/journal_model.rs:720` calls `journal.accept_checkpoint(50, vec![0; MAX_CHECKPOINT + 1])`
      directly in memory, bypassing `split_frame`, `decode_client`, and `host.rs`.
    - `crates/agent-host/src/host.rs:1828-1836` (`a_whole_session_in_process`) and
      `crates/agent-host/tests/host_lifecycle.rs:577-587` (`a_new_client_starts_from_the_accepted_checkpoint`) only test
      `Checkpoint { offset: 0, blob: vec![] }` (`BeforeCurrent`).
    - `crates/agent-host/tests/protocol_codec.rs` never decodes a `ClientMessage::Checkpoint` with
      `blob.len() > MAX_CHECKPOINT`.
  - Fix: add a test (in `crates/agent-host/tests/protocol_codec.rs` and/or an in-process `host.rs` test) sending a
    `Checkpoint` with `MAX_CHECKPOINT + 1` bytes and asserting
    `CheckpointRejected { reason: CheckpointRejection::TooLarge }` followed by a subsequent `Info` reply on the same
    connection.
- **possible_cover**: none
- **proposed_drop**: none

### protocol_codec does not test the oversized Checkpoint decoding exception or host-message per-field ceilings

Reviewer record `g08/f2` (finding); location: crates/agent-host/tests/protocol_codec.rs:773-823, 942-1074 (commit
2a803019f).

- **Reviewed commit**: 2a803019f2f7b1f9067bcf9778aa31e8f8b03ab6
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: The codec test suite does not pin the contract's sole framing exception (that a `Checkpoint` over 16 MiB
  still decodes so the host replies with `CheckpointRejected::TooLarge` rather than closing the connection as
  malformed), nor the per-field maximum length refusals on host messages (`CheckpointRecord`, `Output`, `InfoReply.tag`,
  `Error.message`).
- **Details**: Revised from Turn 1 to cite exact line ranges (`malformed_frames_are_refused` at lines 773-823 and
  `invalid_bodies_are_refused` at lines 942-1074) and include the sibling host-decoder ceiling gaps.
  `crates/agent-host/CONTRACT.md` R-WBBN6 and R-7ZG3F explicitly state: "with one exception: a `Checkpoint` blob over
  `MAX_CHECKPOINT` is rejected by the journal (reason 1), not malformed" (up to what `MAX_FRAME` allows).
  `crates/agent-host/src/protocol.rs:768-771` implements this via `r.bytes(MAX_FRAME)?` for `kind::CHECKPOINT`, while
  `decode_host_v1` enforces `MAX_CHECKPOINT` on `CheckpointRecord` (`protocol.rs:903`), `MAX_OUTPUT_CHUNK` on `Output`
  (`protocol.rs:908`), `MAX_TAG` on `InfoReply` (`protocol.rs:897`), and `MAX_ERROR_MESSAGE` on `Error`
  (`protocol.rs:699`). Searching `crates/agent-host/` confirms that no test passes a `Checkpoint` frame with
  `blob.len() == MAX_CHECKPOINT + 1` through `decode_client` (so changing `protocol.rs:770` to
  `r.bytes(MAX_CHECKPOINT)?` would pass the entire suite while breaking R-WBBN6/R-7ZG3F by closing the connection with
  `ErrorCode::Malformed`), and `invalid_bodies_are_refused` does not test `decode_host` rejecting `CheckpointRecord`
  (`MAX_CHECKPOINT + 1`), `Output` (`MAX_OUTPUT_CHUNK + 1`), `InfoReply` (`MAX_TAG + 1`), or raw wire `Error`
  (`MAX_ERROR_MESSAGE + 1`). To verify/fix: add assertions in `crates/agent-host/tests/protocol_codec.rs` verifying that
  `ClientMessage::Checkpoint` with `MAX_CHECKPOINT + 1` bytes splits under `MAX_FRAME` and decodes as `Ok(...)`, and
  that `decode_host` refuses oversized `CheckpointRecord`, `Output`, `InfoReply.tag`, and wire `Error.message` frames
  with `Malformed("field too long")`.
- **possible_cover**: none
- **proposed_drop**: none

### checkpoint_rejections_come_in_order never tests simultaneous rejection conditions

Reviewer record `g08/f1` (finding); location: crates/agent-host/tests/journal_model.rs:715-749 (commit 2a803019f).

- **Reviewed commit**: 2a803019f2f7b1f9067bcf9778aa31e8f8b03ab6
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: The test meant to enforce the precedence order of checkpoint rejection reasons checks each rejection
  condition in isolation, so reordering the size check after the offset checks in the journal would pass the test suite.
- **Details**: `crates/agent-host/CONTRACT.md` R-7ZG3F specifies that checkpoint rejection reasons are returned in
  order: (1) `TooLarge`, (2) `BeforeCurrent`, (3) `AfterEnd`, and cites
  `enforced_by: test:tests/journal_model.rs::checkpoint_rejections_come_in_order`. In
  `crates/agent-host/tests/journal_model.rs:716-749`, every failing `accept_checkpoint` call violates only one condition
  at a time: line 720 passes `MAX_CHECKPOINT + 1` bytes at valid offset `50`, line 729 passes empty blob at offset
  `10 < 50`, and line 733 passes empty blob at offset `101 > 100`. Because `BeforeCurrent` and `AfterEnd` are mutually
  exclusive (`checkpoint <= end`), the only precedence pairs that can occur simultaneously are `TooLarge` +
  `BeforeCurrent` and `TooLarge` + `AfterEnd`, neither of which is tested anywhere in `crates/agent-host/`. Note that
  `crates/agent-host/src/journal.rs:279-287` currently checks the three conditions in the specified order; the gap is
  strictly in test enforcement (a mutation reordering the `blob.len() > MAX_CHECKPOINT` check after the offset checks
  would survive). To verify/fix: add assertions in `checkpoint_rejections_come_in_order` (after accepting the checkpoint
  at offset 50) that `accept_checkpoint(10, vec![0; MAX_CHECKPOINT + 1])` and
  `accept_checkpoint(101, vec![0; MAX_CHECKPOINT + 1])` both return `Err(CheckpointRejection::TooLarge)` without
  mutating journal state.
- **possible_cover**: none
- **proposed_drop**: none

### pre_exec dup2 onto low fd 7 clobbers std::process::Command's exec-error pipe, breaking the post-exec premise check

Reviewer record `g09/f2` (finding); location: crates/agent-host/tests/host_process.rs:413-434 (commit 2a803019f).

**Reviewed commit**: 2a803019f2f7b1f9067bcf9778aa31e8f8b03ab6 **Suggested bucket**: other (confined to integration test
fixture) **Confidence**: confirmed (by source analysis of `std::process::Command::spawn` pipe allocation order and the
hardcoded fd number) **TLDR**: The descriptor-inheritance test duplicates a test file onto fd 7 inside `pre_exec`, which
collides with Rust's internal exec-error pipe in `Command::spawn()`, causing `spawn()` to return before `execve()`
completes and weakening the premise check that inspects the child after `exec`. **Details**: In
`crates/agent-host/tests/host_process.rs:410-434`
(`descriptors_are_not_inherited_and_the_host_does_not_pin_a_directory`), the test opens `leak` (fd 3 in a fresh nextest
process with fds 0..=2 open), picks `target = if leak_fd == 7 { 8 } else { 7 }` (= 7), and calls
`command.stdin(Stdio::piped()).spawn()`. Internally, `std::process::Command::spawn()` allocates the stdin pipe (fds 4
and 5) and then its internal exec-error pipe (fds 6 and 7, write end at fd 7 with `O_CLOEXEC`). In the child's
`pre_exec`, `libc::dup2(leak_fd, 7)` closes fd 7 (the exec-error pipe's write end) before `execve()`. Because the parent
has already closed its copy of the write end, the parent's read on fd 6 immediately observes EOF and `spawn()` returns
before `execve()` finishes. Consequently:

- `descriptors(child.id())` at `host_process.rs:429` can inspect the pre-`exec` forked test process rather than the
  post-`exec` `agent-host` starter (undermining the premise check that the descriptor survived `exec`).
- If `execve()` fails, the child writes the 8-byte errno payload to fd 7 (now the writable `leak` file) while the parent
  believes `spawn()` succeeded. (Revision from Turn 1: re-checking `crates/farhelm/tests/agent_host_entry.rs:176-210`
  (`an_agent_host_holds_no_version_of_farhelm`), which uses `target = 8` or `9`, shows that when fds 0..=2 are open,
  `lock` + `probe` + `stdin` pipe + `stderr` pipe push `Command::spawn()`'s exec-error pipe write end to fd >= 10, so
  `agent_host_entry.rs` avoids colliding with the exec-error pipe in the normal case — though switching it to a high fd
  too is safer. `crates/terminal-host/tests/host_process.rs:518` shares the same pre-existing low-fd pattern outside
  this commit range.) **How to verify**: Inspect open fds right before `dup2(leak_fd, target)` in `pre_exec` under
  nextest; fd 7 is open as an anonymous pipe (Rust's exec-error pipe). **Fix**: Pick a high target fd well above
  `Command::spawn()`'s internal pipes (e.g., `const TARGET_FD: i32 = 64;` with fallback `65` if `leak_fd == 64`).
  **possible_cover**: none **proposed_drop**: none

### No agent-host process or loop test verifies independent StreamClosed records per pipe on real pipes

Reviewer record `g09/f3` (finding); location: crates/agent-host/tests/host_lifecycle.rs (commit 2a803019f).

**Reviewed commit**: 2a803019f2f7b1f9067bcf9778aa31e8f8b03ab6 **Suggested bucket**: other (test coverage gap in
`agent-host`) **Confidence**: confirmed (verified by searching all files under `crates/agent-host/` for `StreamClosed`)
**TLDR**: The `agent-host` integration and loop test suites never assert `HostMessage::StreamClosed` on real pipes,
leaving the live single-pipe-close behavior that direct-agent error detection depends on unpinned at the host boundary.
**Details**: `crates/agent-host/CONTRACT.md` R-W8GJX promises that a live child closing one output pipe ends that pipe
independently while the other pipe keeps delivering output, and that the host journals one `StreamClosed` record per
pipe (`Stream::Stdout` / `Stream::Stderr`) at the current offset. The supervisor's direct-agent runtime relies directly
on this behavior (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-8SQ2T: stdout closing without exit becomes
an Error quoting the last stderr lines, while stderr closing is not). However, across all of `crates/agent-host/`:

- `crates/agent-host/tests/host_lifecycle.rs` and `crates/agent-host/tests/host_process.rs` contain zero references to
  `StreamClosed` (`common::Client::output_to_exit` ignores it via `_ => {}` at
  `crates/agent-host/tests/common/mod.rs:455`).
- `crates/agent-host/src/host.rs` in-process tests also never assert `HostMessage::StreamClosed`.
- `StreamClosed` is only exercised by `tests/protocol_codec.rs` (frame encoding/decoding) and `tests/journal_model.rs`
  (calling `Journal::push_stream_closed` directly), never through `Host::read_output` on real OS pipes.
- Additionally, `InfoReply` during the post-reap `EXIT_DRAIN_TIME` window (R-BEYC2: `child = 1` before `Exited` is
  journaled) is not exercised by `host_lifecycle.rs` / `host_process.rs` (nor by `src/host.rs` unit tests), and
  `Shutdown` stdin cutoff (R-2EFTN) is tested only in-process (`src/host.rs:2317`) rather than in `host_lifecycle.rs`.
  **How to verify**: Run `rg -n StreamClosed crates/agent-host/tests/ crates/agent-host/src/host.rs` — zero matches in
  `host_lifecycle.rs`, `host_process.rs`, and `src/host.rs`. **Fix**: Add a process-level test in
  `crates/agent-host/tests/host_lifecycle.rs` where a live child closes stdout (`exec 1>&-`), writes to stderr, and
  stays running until released: assert `HostMessage::StreamClosed { stream: Stream::Stdout, .. }` arrives while
  `info.child_exit.is_none()`, that subsequent stderr `Output` still arrives, and that
  `StreamClosed { stream: Stream::Stderr, .. }` arrives only after stderr closes (at most once per pipe). Cite the new
  test in `crates/agent-host/CONTRACT.md` R-W8GJX's `enforced_by`. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g07/f1` (finding, verified), group `g07-agent-host-runtime`, findings log line 2
- `g07/f2` (finding, verified), group `g07-agent-host-runtime`, findings log line 8
- `g08/f2` (finding, duplicate), group `g08-agent-host-proto-journal-spawn`, findings log line 8
- `g08/f1` (finding, verified), group `g08-agent-host-proto-journal-spawn`, findings log line 1
- `g09/f2` (finding, verified), group `g09-agent-host-lifecycle-tests-and-cli`, findings log line 10
- `g09/f3` (finding, verified), group `g09-agent-host-lifecycle-tests-and-cli`, findings log line 8
