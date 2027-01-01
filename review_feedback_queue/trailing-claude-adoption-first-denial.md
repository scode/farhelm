# An inherited prompt can have its first approval automatically denied before the supervisor polls for write confirmation

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the supervisor reconnects while a prompt is still going to Claude, a quick request for a decision can be refused
without giving the user a choice.

## Details

Review report permissions-1/l2 on 63712e24779a85ba9634bce48f277ee55465d21e

In crates/farhelm-supervisor/src/direct_agent/, runtime.rs:3413-3449 restores accepted but unfinished writes as
inherited. The new connection gets no acknowledgement for those writes (crates/agent-host/CONTRACT.md:699-710).
runtime.rs:265,7442-7492,7556-7585,7651-7655 continues feeding output while checking the cursor every 250 ms, even
before processing the poll response. If the pipe drains and Claude requests approval during that interval,
claude/turns.rs:139-156 still sees written=false. claude/requests.rs:873-885 permanently denies the callback.
runtime.rs:3482-3487 confirms too late. A normal already-written adoption does recover at runtime.rs:3426-3430. Verify
by tracing these two orderings. Keep the confirmation requirement of R-2G0T3, but synchronize an up-to-date host cursor
before deciding an otherwise eligible inherited request. The test at claude/mod.rs:1730 acknowledges before adoption.

Suggested bucket: other, a timing-dependent unnecessary refusal without lost work.

Confidence: likely. The host contract allows the ordering. How often Claude asks before the next poll is unverified.

Synthesis: Rechecked the event path. Even inside an Info request, Feed::take calls on_event immediately before
finish_poll settles inherited input. No duplicate in adoption-1 or the adapter logs. Adoption-1/f1 concerns matching
answer receipts after decisions, whereas this refusal occurs before the choice reaches the viewer.

Possible cover: R-2G0T3 requires confirmation but does not require refusing before checking an inherited write.

Proposed drop: none.
