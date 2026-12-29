# Promptless environment launches can open or offer to rename a child instead of the launched session

Reviewed commit: a0741ad30221abe8a988f33a3b10cdce58c4903e

## TLDR

A launch without a first message can open a different session or report the wrong session as started.

## Details

Review messages-13/l2 at a0741ad30221abe8a988f33a3b10cdce58c4903e introduced the split and regression assertion,
retaining an older timestamp heuristic.

R-F49YG permits a child before the read. R-P62NG describes clock ties, backwards timestamps and deletion. In
crates/gui/farhelm-gui/src/launcher/launch.rs:1485-1495,1527,1551-1580 the promptless branch picks the earliest
timestamp even with an authoritative original. The test launcher/environment_launch_tests.rs:553-563 explicitly expects
child. Follow the result through launch.rs:1240,1638-1661 to selection, quick-launch naming or Started. R-C6E1B requires
the launch's own session. Use the unique sequence 1 on an uncut list for both cases, omitting navigation if unknown.
Reverse the child assertion and cover child alone. Synthesis: crates/farhelm-supervisor/src/store.rs:3438-3459,3492-3496
confirms durable allocation within the insert transaction. The test's prompt-bearing branch checks truncation and
absence of sequence 1 correctly. The incorrect child expectation is specifically in the no-message branch.

Suggested bucket: other, rare wrong navigation. Confidence: confirmed by source, no execution.

Possible coverage: R-P62NG only requires binding the message, does not authorize wrong navigation.
