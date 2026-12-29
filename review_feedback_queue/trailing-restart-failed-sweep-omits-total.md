# Restart after a failed sweep omits the total when one queued message was saved and another was only in memory

Reviewed commit: 04859e8ee34e28a8cfb28581b501c1767db463dd

## TLDR

Two messages lost together can get separate warnings without the promised combined count of messages and files.

## Details

Review lifecycle-8/l7 at 04859e8ee34e28a8cfb28581b501c1767db463dd

CONTRACT/direct-agents.md:803-827 R-ATSYP permits multiple queued prompts while permission waits and requires one more
line with both totals. Under crates/farhelm-supervisor/src/, compare service/core/tests/direct_agents.rs:13404-13481
(failed sweep, runtime gone, host survives, one unsaved prompt) with an earlier queued prompt already checkpointed
during the same wait. direct_agent/INTERNALS.md:412-424 R-BQ832 puts both in one Restart recovery.
direct_agent/runtime.rs:3346-3359 finishes the host's new losses before service/core/direct_agents.rs:3067-3069 uses
#6958's previous_prompts fallback even without a runtime. runtime.rs:3805-3812 and prompts.rs:209-222,438-455 settle the
missing ID with a fresh counter. Neither singleton triggers prompts.rs:407-418. Share the counter for newly settled
losses until missing IDs are merged, excluding previously reported losses. Check the retry transcript below the
separator for both individual messages and one total.

Suggested bucket: other, both texts and individual warnings remain. Confidence: confirmed by static inspection. R-ACCKR
direct_agent/CONTRACT.md:3005 and R-ATSYP cover messages lost in the same restart.

Possible coverage: messages-10/l6 concerns adoption, this path privately reads a surviving host then adds unsaved
prompts outside that read.
