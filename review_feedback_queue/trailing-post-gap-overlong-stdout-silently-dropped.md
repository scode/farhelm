# An overlong stdout reply arriving as the first line after a journal gap is silently dropped without recovery

Reviewed commit: 00680fbf304a6073a5015ce868f5a6c771c1636d

## TLDR

If a direct-agent session hits any journal gap (such as noisy stderr overflowing the shared journal during checkout prep
or while the agent is idle) and the agent's very next stdout message exceeds 4 MiB, Farhelm silently discards that
message with no warning and without running lost-output recovery. If that message was a startup reply, `/clear` answer,
or clear setup answer, the session hangs until Restart.

## Details

Bucket: `high`. From the trailing review of
`fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Lines::overflows` and `Lines::feed` gate overlong-line dropping on `!self.skipping`

Reviewer record `clear-recovery-and-status/f2` (finding, log line 2); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:414-451, 469-471, 959` (at tip
`847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `00680fbf304a6073a5015ce868f5a6c771c1636d` (still present at
  `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `high` (silent permanent wedge of startup or `/clear` when a stderr or idle journal gap precedes an
  overlong agent reply; violates `R-2G0T3`)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

`Core::on_gap` (`runtime.rs:1065-1068`) sets `self.stdout = Lines { partial: Vec::new(), skipping: true }`. Because
stdout and stderr share one journal (`crates/agent-host/CONTRACT.md`, `R-02TNB`), a gap often ends on a clean stdout
newline boundary (for example, stderr overflowing during checkout prep before the agent writes anything to stdout, or a
gap while the agent is idle), leaving `self.stdout.skipping == true` until the next stdout `\n`.

Commit `00680fbf304a6073a5015ce868f5a6c771c1636d` (#5616) changed `Core::on_stdout` (`runtime.rs:959`) and `Lines::feed`
(`runtime.rs:414-451`) to treat overlong (>4 MiB) stdout lines as a driver step (`on_dropped`) per
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-2G0T3`, but both paths gate overlong detection on
`!self.skipping`:

1. `Lines::overflows` (`runtime.rs:469-471`) returns `!self.skipping && self.partial.len() + len > max`, which is always
   `false` while `skipping` is `true`, skipping `self.step_room()` backpressure admission when crossing the bound
   mid-line.
2. In `Lines::feed` (`runtime.rs:414-425`), when `\n` arrives while `self.skipping` is `true`,
   `if whole_json && line.len() + head.len() <= max` is `false` for a >4 MiB line; it clears `skipping` and discards the
   line without pushing anything to `dropped`.
3. When a >4 MiB line arrives in chunks without `\n` while `self.skipping` is `true` (`runtime.rs:447-451`), once
   `self.partial.len() + rest.len() > max` it hits `else { self.partial.clear(); }` — again without pushing to
   `dropped`.

Concrete failure sequence: an idle session encounters a journal gap (`stdout.skipping = true`). The user runs `/clear`
(or an adopted unwritten `/clear` from `#5612` is in flight). The agent's first stdout line after the gap is a >4 MiB
reply to `session/new` (or a startup reply after a checkout-prep stderr gap). Neither the `longer than 4 MiB` warning
nor `Core::dropped_line` / `AcpDriver::on_dropped` runs. The driver waits for that dropped reply forever, keeping
startup in `Starting` or `/clear` wedged until Restart. Violates `R-2G0T3`
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`).

How to verify: unit test in `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs`: take an idle session, trigger
`on_gap(at, at + 10, ...)` (leaving `stdout.skipping == true`), send `DirectAgentInput::NewConversation`, mark it sent,
then feed `overlong_reply(...)` on stdout; observe zero warnings and `/clear` permanently stuck.

Fix: distinguish in `Lines` between post-gap inspection (where the first line has not yet been dropped and an overflow
past `max` should capture `dropped_head`, transition to post-overflow skipping, admit `step_room`, warn, and call
`dropped_line`) and post-overflow skipping (where the current line was already dropped and its remaining tail until `\n`
must be ignored silently). Check checkpoint compatibility for restored `stdout_skipping: bool` so a restored
post-overflow tail does not re-warn if it also exceeds 4 MiB.

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `clear-recovery-and-status/f2` (finding), group `clear-recovery-and-status`, findings log line 2
