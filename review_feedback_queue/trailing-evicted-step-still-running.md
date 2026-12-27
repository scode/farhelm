# An evicted replay step can keep saying running after a successful load and agent exit

Reviewed commit: 24808aca5a6c7ef4d72c7325f0fc7057aa34b872

## TLDR

A long replay can show a step still running from a previous agent even after the new agent exits.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l10` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:5071`.

Preexisting case left uncovered by #6247. Source only.
crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:13239-13261 supplies 257 starts during load and checks eviction,
but only checks the permission guard after load. At acp.rs:4751-4761 eviction sends no ending. At 3717-3729,5071-5083
only remaining calls get endings. runtime.rs:1911-1939 scans retained history on failed restoration only. The first
start fits easily with 256 other small calls under the 8192-event and 2 MiB bounds. On exit acp.rs:5744 can no longer
end it. crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1463-1469,2452,2657 leaves the row running. R-A6JEC
CONTRACT.md:1348-1349 requires cancellation of replayed steps left running. Check the first ID's finish in the existing
test, settle evicted replay calls on eviction or reconcile surviving drawers on successful replay before the first
prompt.

Suggested bucket: other for stale history under heavy replay.

Confidence: confirmed by source.

Possible cover: R-MG4R6 limits exit cancellation to tracked calls and R-2G0T3 specifies eviction, but neither qualifies
R-A6JEC's successful replay guarantee. This is distinct from multiple drawers for one ID.

Proposed drop: none
