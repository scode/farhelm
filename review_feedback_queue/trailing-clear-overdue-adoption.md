# An overdue unsent Clear on adoption permanently blocks sending and Restart

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the supervisor stops before forwarding Clear and returns over a minute later, Claude never receives the command. The
session waits forever for its answer and loses its Restart target.

## Details

Review report launch-2/l7 on 181c18e1fa24a35425e53e3208daa1de0a754f12

Under crates/farhelm-supervisor/src/direct_agent/, runtime.rs:7356–7361 permits an orderly stop checkpoint with
unassigned input. Even an assigned Clear never accepted by the host is unassigned at 3413–3434. Adoption withdraws
capture (7335–7342) and checks deadlines before flush (7402–7414). claude/clear.rs:121–125 starts a 60s clock at request
time. claude/mod.rs:224–236 then clears the deadline and withdraws unsent input. runtime.rs:2954–2975,3221–3223 drops
this Clear without notifying claude/runtime.rs:161–162. Nothing can answer it. claude/runtime.rs:309–319 still withholds
capture and claude/queue.rs refuses prompts. Trace an idle saved session through that ordering with an open host and no
journal gap. Distinguish proven non-handoff from ambiguous delivery. Synthesis narrows the fix to preserving the pending
write. CONTRACT.md:1617–1623,1651–1654 says “One the host never accepted is sent again.” A refusal would require a
change to this rule. runtime.rs:1148–1174 allows expiry once journal catch-up is complete with room for a step,
including an empty tail. Keep sending and Restart suspended on timeout as specified while allowing the recorded,
never-accepted Clear to reach the host. claude/mod.rs:3450–3482 supplies a later reset manually, and
runtime/tests.rs:15229–15249 waits for delivery before reconnecting. Neither checks this unsent case.

Suggested bucket: high, a usable conversation becomes unavailable in Farhelm after supervisor downtime. No demonstrated
deletion of vendor data.

Confidence: confirmed by source only

Possible cover: R-BWGME pauses on timeout but does not authorize abandoning a known-unsent recorded request. R-650Q4
explicitly requires replay.

Proposed drop: none
