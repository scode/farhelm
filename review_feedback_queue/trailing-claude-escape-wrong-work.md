# Escape on a dispatched prompt can interrupt autonomous work instead and leave the prompt running

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Claude can start work on a background notification while a prompt waits for pickup. The pane attributes that work to the
prompt and Escape can stop the wrong turn.

## Details

Review report adapter-1/l2 on 9d189cc6041b9d610a24df721b540fe9cb79dabf

Under crates/farhelm-supervisor/src/direct_agent/, claude/turns.rs:1-3 explicitly anticipates this interleaving.
Dispatch at 191-207 occupies the only clock. At 363-382 a root assistant or stream event without the dispatch UUID
cannot open its own turn, and its result leaves the submission open. claude/mod.rs:613-631 still displays the answer.
turns.rs:254-286 marks the submission interrupted and sends an untargeted interrupt. claude-v2.mjs:1062-1068 checks
target only for compact. Trace interrupt_misses_the_queued_prompt in turns.rs, which expects this miss and a refused
second interrupt. The warning at 318-333 comes after the action. R-S4ME6 requires autonomous timing and R-HCKBW limits
the stop to its named work. Track outstanding dispatch separately from autonomous work and check identity at adapter
handoff, refusing an ambiguous interrupt without consuming the prompt's stop.

Suggested bucket: high, wrong work is interrupted and the user must stop the session to halt the intended work.
Confidence: confirmed by source and the specified interleaving, no execution.

Possible cover: R-ATSYP allows stopping background agents incidentally, not substituting another root turn.

Proposed drop: none.
