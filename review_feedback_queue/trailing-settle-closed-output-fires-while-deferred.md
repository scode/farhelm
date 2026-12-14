# Core::settle_closed_output fires while output is deferred, marking an exited agent as Error

Reviewed commit: a17b28319fff70a89acff74c0f9ac671bc47ada6

## TLDR

If an agent closes stdout and exits while output processing is deferred during a busy step, the closed-output grace
timer can still fire and mark the cleanly exited session as an error while dropping unwritten input.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Core::settle_closed_output fires while output is deferred, marking a cleanly exited agent as Error and wiping unwritten intents

Reviewer record `acp-busy-order/f1` (finding, log line 7); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:989`.

Reviewed commit: a17b28319fff70a89acff74c0f9ac671bc47ada6 Suggested bucket: other (narrow trigger requiring
`!step_room()`, clean stdout EOF with no partial line, a journal gap on stderr setting `deferred = true`, and stdin
remaining unread for 5 seconds; causes false persistent `Error` status and premature intent discard rather than silent
loss of user-owned files) Confidence: confirmed proposed_drop: none possible_cover: none Caveats: Trigger requires all
of: (1) unwritten intents leave `!self.step_room()` while `self.deferred` is still `false` (e.g., the last whole line
fit and left `intents.len() > MAX_INTENTS - step_bound.messages`), (2) stdout closes cleanly with no unterminated last
line (`!self.stdout.has_last_line()`), so `on_stream_closed(Stream::Stdout)` sets `self.stdout_closed = true` and
`self.output_closed_at = Some(now)` without deferring, (3) a journal `Gap` (e.g., from heavy stderr output) arrives
before `Exited` and triggers `on_gap` -> `self.defer_at(self.offset)` setting `self.deferred = true`, and (4) the
agent's stdin stays blocked for `CLOSED_OUTPUT_GRACE_MS` (5 seconds, e.g., a child process still holds stdin open).
TLDR: Under a narrow sequence where an ACP agent with a full reply backlog closes stdout cleanly, overflows stderr
enough to trigger output deferral, and exits while something still holds stdin open for five seconds, Farhelm ignores
the agent's exit while deferred yet lets the five-second closed-stdout timer expire anyway—falsely marking the cleanly
exited session as an Error ("the agent closed its output while still running") and prematurely dropping pending outbound
messages. Details:

- In `crates/farhelm-supervisor/src/direct_agent/runtime.rs` (commit `a17b28319fff70a89acff74c0f9ac671bc47ada6`, lines
  817-895 in patch; lines 869-1013 at HEAD `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`):
  - `Core::on_stream_closed` (`runtime.rs:949-971`) only defers `Stream::Stdout` when
    `self.stdout.has_last_line() && !self.step_room()`. If stdout closes cleanly at a newline boundary while
    `!self.step_room()` (and `self.deferred == false`), it sets `self.stdout_closed = true` and
    `self.output_closed_at = Some(now_ms)`.
  - `Core::on_gap` (`runtime.rs:869-876`) checks `if !self.step_room() { self.defer_at(self.offset); return; }`
    regardless of `self.stdout_closed`, setting `self.deferred = true` while `self.stdout_closed` is already `true`.
  - `Core::on_exited` (`runtime.rs:905-909`) ignores the host's `Exited` record while `self.deferred` is `true`
    (`if self.deferred || self.exit.is_some() { return; }`), relying on `resume_deferred_output` to replay `Exited`
    later.
  - However, `Core::settle_closed_output` (`runtime.rs:989-1001`) and `Core::closed_output_grace_left`
    (`runtime.rs:1005-1013`), called unconditionally every iteration of `serve` (`runtime.rs:3098-3103`), do NOT check
    `self.deferred`:
    ```rust
    pub(crate) fn settle_closed_output(&mut self, now_ms: u64) {
        if !self.stdout_closed || self.exit.is_some() || self.error.is_some() {
            return;
        }
        let closed_at = *self.output_closed_at.get_or_insert(now_ms);
        if now_ms.saturating_sub(closed_at) < CLOSED_OUTPUT_GRACE_MS {
            return;
        }
        self.error = Some("the agent closed its output while still running".to_string());
        self.dirty = true;
        self.end_driver(now_ms);
        self.notice(NoticeKind::Error, self.error.clone().unwrap_or_default());
    }
    ```
- Consequently, once 5 seconds elapse while `self.deferred == true` (during which `on_exited` is explicitly gated off),
  `settle_closed_output` fires, sets `self.error` (which permanently overrides `Exited` under `R-N0Z5E` even after
  `resume_deferred_output` later replays `Exited(0)`), and calls `end_driver` (`runtime.rs:1015-1031`), which clears
  `self.intents` (emitting "was not delivered: the agent ended" warnings and prematurely allowing `deferral_can_end()`
  to trigger).
- Note `R-PS4ZX`'s accepted gap covers keeping the last live status while output is deferred and stdin stays open, not
  falsely firing `R-8SQ2T`'s closed-stdout Error while `Exited` is suppressed by deferral.
- Verification: Unit test on `Core`: fill `intents` to `MAX_INTENTS - bound.messages + 1` with whole lines (not
  deferred), call `core.on_stream_closed(Stream::Stdout, 1_000)`, call `core.on_gap(offset, offset + 10, 1_001)` (sets
  `deferred = true`), call `core.on_exited(ChildExit::Code(0), 1_002)` (ignored), then call
  `core.settle_closed_output(7_000)` -> observe `core.error == Some("the agent closed its output while still running")`
  and `core.intents.is_empty()`.
- Fix: Return early in `settle_closed_output` and `closed_output_grace_left` when `self.deferred` is `true` (and clear
  `self.output_closed_at = None` in `defer_at` or `resume_output` so the 5-second grace starts fresh after deferred
  output—including any replayed `Exited` record—resumes).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-busy-order/f1` (finding), group `acp-busy-order`, findings log line 7
