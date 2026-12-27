# A damaged first reply after adoption can strand /clear and every prompt waiting behind it

Reviewed commit: 24177c057fedfea17ac33bf18eec9c4e53578356

## TLDR

When the supervisor reconnects while the host has accepted a clear but has not yet written it, a damaged reply can leave
the session waiting forever despite the new recovery.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l7` at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1137`.

Source only. crates/agent-host/CONTRACT.md:648-650 defines end as the next byte offset.
crates/farhelm-supervisor/src/direct_agent/runtime.rs:2139-2142 stores this boundary for inherited input. Corrected
unsent call line and verified the ordering in synthesis. crates/agent-host/src/host.rs:206-217,707-739 keeps a blocked
write across connections. runtime.rs:4774-4796 applies events even during Info before settling inherited input. A reply
can be the first output after the sample, starting exactly at end, before another Info settles the intent. Lines
1084,1101,1137,1249-1255 pass its start into the inclusive test at 402. Equality proves a gap ending there predates the
request, but not a line starting there. acp.rs:5640-5655 then keeps waiting, and runtime.rs:2165-2183 later removes
delivered input without revisiting the damaged line. R-BWGME and R-2G0T3 require recovery. Compare the first byte
strictly below end for line loss, or pass the position after the first byte. Preserve the inclusive gap-end comparison.
Contrast runtime/tests.rs:5846-5905 with 6336-6371 which uses only live delivery.

Suggested bucket: high for a stuck clear holding prompts and blocking Restart while they wait.

Confidence: confirmed by source given this ordering. No runtime observation.

Possible cover: none

Proposed drop: none
