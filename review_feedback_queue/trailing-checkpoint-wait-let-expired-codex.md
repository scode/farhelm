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
