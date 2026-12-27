# An unreported start can shut down a responsive agent host before reading its child, leaving the agent running

Reviewed commit: 8b4059722f723401e054df8caf4b50e230f2dc5b

## TLDR

Likely, based on source inspection. A failed direct start can leave an agent running without a session to stop it on an
unscoped host.

## Details

This item covers the early shutdown of an unreported direct start. The independent check split the subsequent retry in
create-2/l1 into the separate responsive-host finding, history-1/l9. Compare delete-1/l6 for the terminal path.

### Evidence at the reviewed revision

This item covers the early shutdown of an unreported direct start. The independent check split the subsequent retry in
create-2/l1 into the separate responsive-host finding, history-1/l9. Compare delete-1/l6 for the terminal path.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `history-1/l4` at `crates/farhelm-supervisor/src/hosts/spawn.rs:635`.

Commit `8b4059722f723401e054df8caf4b50e230f2dc5b` (incomplete fix, pre-existing route).

In crates/farhelm-supervisor/src/hosts/spawn.rs:612–638, a first stage killed after its second stage reports ready takes
end_unreported_host. Lines 744–778 issue Hello and Shutdown without reading the available child. Socket removal returns
Abandoned. service/core/direct_agents.rs:1914–1919,2017–2020 only pin MayRemain. service/core.rs:12825–12894 can then
abandon the row after a marker-only sweep. A child ignoring hangup with no readable marker survives. Compare the
stand-in at service/core/tests/failed_creates.rs:1101–1107, which specifically avoids the real early shutdown. Hand the
responsive socket to the rooted caller before Shutdown or carry the pin out of spawn.

Suggested bucket: high, an unseen running agent after a failed start.

Confidence: likely, source only, requires the child to be running without a visible marker and ignore hangup by the
first-stage failure. Additional evidence: crates/agent-host/CONTRACT.md:285–300 explicitly describes the window after
exec and readiness but before first-stage exit, and lines 370–385 put surviving children on the client.
crates/farhelm-supervisor/src/hosts/CONTRACT.md R-BTB50 requires ending the host but does not require doing so without
pinning. R-XJFA6 needs a supervisor crash or two rare faults, whereas a single starter failure suffices for a program
normally ignoring hangup with no readable marker. The Abandoned mapping is at direct_agents.rs:1923.

Possible cover: R-KQHJK allows no root when no host is left, but here Farhelm proactively ends a responding host before
trying to pin. R-MP3CE and R-M2CHK limit guarantees for unidentifiable processes.

Proposed drop: none.

Synthesis: Consolidate with delete-1/l6. The shared end_unreported_host drops the opportunity to pin before either
host-specific caller receives Nothing (terminal service/core/host_launch.rs:673–693). Both host types need coverage.
create-2/l4 and l6 concern a launch already returned to the caller and a background runtime, absent here.

### create-2/l1 — The later fix covers only some lost starts, with two remaining routes already identified by history-1/l4 and l9

`crates/farhelm-supervisor/src/hosts/spawn.rs:635`

Commit `5e205d6e7f36279112bf3c00f8369996956f95ec`

A failed start can leave an unmarked agent running beyond cleanup.

Correction to previous candidate. #6090 inherits the unreported-start path, and 8b4059722 only partially repairs the
missing pin. In crates/farhelm-supervisor/src/hosts/spawn.rs:635,749–778 a responsive host can receive Shutdown before
Info, then service/core/direct_agents.rs:1923,2017 interprets Abandoned as no root. Separately after MayRemain, first
connection failure at 3260–3272 leads to 2022–2029 and 3172–3174, a fresh shutdown with no pin even if it now answers.
Verify against R-KQHJK and preserve the pin at both contacts before Shutdown. These are distinct from my l4 and l6 which
follow successful spawn and failed database confirmation.

Suggested bucket: high, untracked survivor

Confidence: likely, needs an unmarked hangup survivor without a scope

Possible cover: history-1/l4 and history-1/l9 cover both routes. Consolidate there. R-KQHJK permits no root when no host
remains but these hosts answer.

Proposed drop: none
