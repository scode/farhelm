# Claude’s contract requires a summary after each successful root result but the queue test requires skipping it

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

With messages queued, Claude can keep showing the count from before the completed turn until another turn finishes.

## Details

Review report compact-5/l6 on 222250701cfb01d2749c0bd1c4d8a216b4614408

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:854-858 and 3609-3615 require a read after ordinary
successful root results. claude/compact.rs:554-559,574-590 intentionally skips the request entirely if another prompt
waits. autonomous_root_turns_refresh_or_retire_the_previous_sample at 1248-1262 requires just the send and the previous
count. This is different from ignoring a superseded answer, especially when dispatch fails in claude/queue.rs:165-178.
Root CONTRACT/direct-agents.md:1658-1664 allows lag, so reconcile the module summary and detail with the intended queue
exception and define what happens if nothing actually dispatches, or request the read without delaying a send and adjust
the outbound bound and test.

Suggested bucket: other, contract mismatch on a permitted lagging estimate. Confidence: confirmed by source.

Possible cover: R-3VV6W allows lag but does not waive R-KJKNC's explicit request requirement.

Proposed drop: none
