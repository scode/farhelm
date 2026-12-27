# A failed first stage can leave a running agent on macOS even when its host answered shutdown

Reviewed commit: 299c194624fb6c2d9cd06334861c0801333b2b10

## TLDR

A failed start can leave an agent running without its session on a Mac if the launcher dies just after the terminal is
ready and the agent ignores hangup and lacks a readable marker.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-1/l6` at `crates/farhelm-supervisor/src/hosts/spawn.rs:635`.

Commit `299c194624fb6c2d9cd06334861c0801333b2b10` (incomplete fix, pre-existing spawn branch)

crates/terminal-host/SPEC.md:102-106 explicitly permits the ready second stage to keep serving after the first dies.
crates/farhelm-supervisor/src/hosts/spawn.rs:612-638,749-778 ends that answering host with Hello and Shutdown alone and
takes socket removal as success. Shutdown only hangs up the terminal and never waits for the agent (SPEC.md:151-155).
service/core/host_launch.rs:673-693 then reports Nothing, bypassing the new tagged child pin. Additional caller
verification at crates/farhelm-supervisor/src/service/core.rs:12727-12732,17066-17096 shows Nothing becomes Ok(None),
which omits both the root and any unreadable-child warning. With no scope or readable marker the sweep has no root.
Compare crates/farhelm/tests/e2e/host_creates.rs:1383-1432, which covers this timing with ordinary sleep, with the
unmarked survivor tests in service/core/tests/failed_creates.rs. Carry a verified child pin or unreadable status from
unfinished-start cleanup into rollback before ending a responsive terminal host. Preserve the lifecycle fallback.

Suggested bucket: high, invisible running agent with no established loss of user work.

Confidence: confirmed by source, no execution.

Possible cover: R-BTB50 and R-FPGPW classify the host end. R-KQHJK and R-VWAAM describe having no pin when no host
remains but this host answered before spawn shut it down. R-SB991 accepts descendants of a dead agent, not the agent
itself.

Proposed drop: none

Synthesis: same spawn branch as history-1/l4 for direct agents. Consolidate with both host types and both callers in
scope. history-1/l9 takes MayRemain and retries instead. Raising to high because the agent can continue working beside a
retry with no session left to stop it, a severe rare consequence. No demonstrated loss of work.
