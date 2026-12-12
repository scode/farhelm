# A long history replay can hide the current startup notices even when setup fails

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

Long history can push the current startup notices out of the snapshot even when setup fails.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `restore/r21`, log line 75, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:948-955`

TLDR When Restart loads a long conversation, reopening the session after setup fails can lose the checkout diagnostics
from that same start.

Details at f677bd92fbe8e8a2e05117c293808c31e9ce5f61 under crates/farhelm-supervisor/src/direct_agent/:
runtime.rs:1009-1025 copies this run’s checkout notices to the oldest end of the replacement transcript and drops the
saved copy on load success. acp.rs:2017-2033 appends replayed history and :1749-1752,915-919,960-970 allows Guarded
setup to fail after that load succeeds. transcript.rs:435-449 takes only the most recent suffix fitting one snapshot.
This can exclude the notices even while they still fit the 2 MiB retained history (:40-46,321-329). GUI
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:257-297 rebuilds solely from that snapshot. Preserve a bounded
allowance for this run’s startup notices ahead of replayed history in Starting and Failed snapshots.

Check an ordinary current build loading history larger than one snapshot then failing configuration and reattaching.

R-20EX4 CONTRACT/checkouts.md:677-680 “The notices show while the agent starts and stay when a stage or the agent's own
setup fails” including when replaying.

R-A6JEC supervisor direct_agent/CONTRACT.md:405-407 says “current run's checkout-preparation notices, which stay”.

Bucket other, confidence confirmed source path on long replay and reattachment only. No runtime observation, no loss of
actual work, the failure itself can remain visible.

possible_cover R-VVYHG CONTRACT/direct-agents.md:61,283-285 and R-ZE9PQ supervisor direct_agent/CONTRACT.md:605-608
bound the history and frame, without specifically accepting omission of current startup diagnostics in favor of older
conversation messages. Distinct from ready/r12 with legacy checkpoint, no checkpoint conversion needed. proposed_drop
false. Reviewed revision acp.rs:878,922,1660-1661,1928-1933 and transcript.rs:435-449 confirm the same sequence.

At tip runtime/tests.rs:682-698,762-795 explicitly covers this setup failure after load but inspects transcript_events()
on a small history. It does not inspect what a fresh viewer actually receives. The load's replay is accepted at
acp.rs:2221-2232. Even a retained notice at the front of an otherwise ordinary replay is missing on reattachment due to
the separate snapshot bound.
