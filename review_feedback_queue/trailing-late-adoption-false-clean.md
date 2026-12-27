# A late direct adoption can turn a missing rollback root into a false clean result

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

A failed create can disappear from the list while its agent keeps running, so a retry can start another beside it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l4` at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1621`.

Under crates/farhelm-supervisor/src, service/core/direct_agents.rs:1608–1634 discards the timeout result and checks host
and child before reading the link. If rollback is descheduled after both reads see None,
direct_agent/runtime.rs:4582–4595 can pin a running child and publish Connected (4216–4220) before the link read.
Connected then returns Ok(None) despite the pin. The same can happen on reconnect after an Unavailable wake.
service/core.rs:17016–17026,17072–17097 can confirm a marker-only sweep on an unscoped host with an unmarked agent. The
later pin is discarded at 13131–13153 on successful host shutdown and sweep. Compare R-KQHJK and the unmarked
hangup-ignoring fixture. Read link before pin, or snapshot adoption and child together, refusing uncertainty.

Suggested bucket: high, possible untracked process and duplicate work, no established loss of user work

Confidence: confirmed source interleaving, not observed at runtime

Possible cover: R-XJFA6 for two independent rare faults. A scheduler pause during normal background adoption does not
require another failed operation. R-M2CHK concerns unidentifiable processes, here the runtime has identified it.

Proposed drop: none
