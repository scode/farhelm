# Off-by-one in `Core::dropped_line` treats an overlong reply starting at `Info::end` as predating an adopted unwritten `/clear`

Reviewed commit: 00680fbf304a6073a5015ce868f5a6c771c1636d

## TLDR

After a supervisor restart adopts a running direct agent in the middle of `/clear` (when the host accepted the clear
request but had not yet written it to the agent), if the agent's very next output is an overlong (>4 MiB) reply to that
`/clear`, Farhelm misclassifies the reply as having been produced before the agent could see the clear. The reply is
dropped without ending the clear, leaving `/clear` stuck forever — queueing every new prompt and refusing every later
`/clear` — until Restart.

## Details

Bucket: `high`. From the trailing review of
`fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Inclusive `line_start` passed to exclusive `Intent::unsent_through` (`<= Info::end`)

Reviewer record `clear-recovery-and-status/f1` (finding, log line 1); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:971, 1086-1092` (at tip
`847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `00680fbf304a6073a5015ce868f5a6c771c1636d` (still present at
  `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `high` (permanent session `/clear` wedge requiring Restart, though rare alignment; no
  security/data-loss bypass because Guarded clear setup holds prompts while wedged)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

Per `crates/agent-host/CONTRACT.md` `R-BEYC2`, `InfoReply::end` is the offset of the _next_ output byte: bytes at
offsets `< info.end` were produced before `Info`, while the byte at offset `info.end` is the first byte produced _after_
`Info`.

In `Core::reconcile` (`runtime.rs:1882`), an inherited unwritten intent sets
`intent.unwritten_through = Some(info.end)`, and `Intent::unsent_through(&self, through: u64)` (`runtime.rs:345-351`)
checks `through <= unwritten`. For `Core::on_gap(_from, to)` (`runtime.rs:1074`), `to` is the exclusive end of the
omitted byte range `[from, to)`, so `to <= info.end` accurately checks that all lost bytes are `< info.end`.

For `Core::on_stdout` (`runtime.rs:971`) and `Core::dropped_line` (`runtime.rs:1086-1092`), however,
`line_start = at.saturating_sub(self.stdout.partial.len() as u64)` is the _inclusive_ 0-based byte offset of the first
byte of the dropped line, yet `dropped_line` passes `start` directly to `self.unsent_through(start)`
(`runtime.rs:1087`). The doc comment at `runtime.rs:311-313` repeats the same off-by-one ("or a dropped overlong line
beginning at or before it (`Core::dropped_line`)").

Concrete failure sequence: an idle session starts `/clear`; the host accepts `session/new` (unwritten) with all prior
stdout ending at `\n` at offset `N` (`info.end == N`, `stdout.partial` empty). Supervisor adopts the host
(`unwritten_through = Some(N)`). Immediately after answering `Info`, the host writes `session/new` to the agent's stdin,
and the agent responds with a >4 MiB reply starting at offset `N`. `on_stdout` computes `line_start = N - 0 = N`.
`dropped_line` calls `unsent_through(N)` -> `N <= N` is `true`, so `NewConversation` (or `ClearSetup`) is reported as
`unsent` to `AcpDriver::on_dropped` -> `on_gap`. The driver keeps waiting for the dropped reply forever.

How to verify: unit test in `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs` mirroring
`an_adopted_clear_unwritten_through_a_gap_keeps_waiting` and `an_overlong_answer_to_a_clear_ends_the_clear`: reconcile
with `written == start` and `info.end == at`, then feed `overlong_reply(...)` at offset `at`; observe the "not cleared"
warning is missing and the clear stays wedged.

Fix: pass the exclusive end of the line's first byte (`start.saturating_add(1)`) to `self.unsent_through(...)` (or
compare `line_start < unwritten`), and update the doc comment at `runtime.rs:312` to say strictly before `Info::end`.

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `clear-recovery-and-status/f1` (finding), group `clear-recovery-and-status`, findings log line 1
