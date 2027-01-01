# A checkpoint wait can let an expired Codex request reach the agent

Reviewed commit: 1a7162b16ecc75104bc0aa3b26d417be6967b4fb

## TLDR

After the machine sleeps during a save, Farhelm can send a message and immediately fail the session for taking too long,
even though it still had the message when the wait expired.

## Details

Review codex-3/l3 at 1a7162b16ecc75104bc0aa3b26d417be6967b4fb

Static source analysis at range end, paths relative to crates/farhelm-supervisor/src/direct_agent. R-CR9TC
(INTERNALS.md:77) requires checking before handing over input. runtime.rs:6552-6562 checks once then releases the lock.
With a single new turn start and replay finished, flush assigns it and awaits publication (6804-6817), including
blocking-pool scheduling at 7030-7032. Suspend across the absolute deadline (codex.rs:524) before that task runs and
resume with a responsive host. take_input (runtime.rs:6860-6905) marks it Handing without rechecking. The next iteration
can time it out (codex.rs:1057-1070,600-616) after it was sent. Compare an expiry before flush, where
runtime.rs:2541-2560 withdraws the prompt. Recheck eligible deadlines under the handoff lock and return to checkpoint
any effects before sending. Cover time advancing between assignment and take_input. Synthesis confirms reachability
through the later prompt path at codex/input.rs:504-520. The test in runtime/tests.rs:416-452 directly settles the timer
across replay, so it would pass if the handoff check were missing. Its wake assertions do not cover time spent in
publication.

Suggested bucket: other because the race requires a long pause and delivery remains tracked. Confidence: confirmed by
source, no execution.

Possible coverage: none

## Review through e9b79ca5 (adapter-1/l8)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

Farhelm can open Claude or request a mode switch after the setup timeout, then report a failed start while work
continues.

Review report adapter-1/l8 on cf4513c37e6a1137eb0bd7d426f00fe91ef8e364

Under crates/farhelm-supervisor/src/direct_agent/, INTERNALS.md:94-100 (R-CR9TC) requires checking under lock before
handoff and failing expired mandatory setup. claude/setup.rs:251-285 stages Open and Auto as Protocol and shares the
60-second deadline. runtime.rs:7410-7413 checks before flush, but :7678-7694 awaits checkpoint acceptance. Trace an
otherwise drained stream with room for a step and the deadline passing during that await. At :7748-7791 only Compact
defers to expiry, so the setup input reaches send_input at :7707-7710. A mode reply during that send can even advance
setup before the next expiry check (claude/mod.rs:292-297,382-392). Recheck eligible driver deadlines for setup too
under the handoff lock, letting expiry and checkpointing run first.

Suggested bucket: other, narrow timing window and no established work loss. Confidence: confirmed by source, no runtime
observation.

Possible cover: compact-2/l2 concerns Compact and unread output. This occurs with fully drained output for protocol
writes.

Proposed drop: none.
