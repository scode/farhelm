# After an unconfirmed shutdown without a pinned host process, every retry uses a stopped runtime and cannot notice the host has ended

Reviewed commit: 2c9f01ac89f8016e58154b4cb81546271c4780c2

## TLDR

A rare failed Close can leave an unusable tab that Farhelm promises to keep closing but cannot clear even after the
terminal exits. Stop hits the same failure.

## Details

Review terminal-3/l4 at 2c9f01ac89f8016e58154b4cb81546271c4780c2

Static trace, paths under crates/farhelm-supervisor/src/. hosts/process.rs:73-80,110-113 allows a transient process
identity read failure. hosts/terminal.rs:1926-44,2103-05 accepts a pinned child with no host peer. A first Close while
readable can reach shutdown. If shutdown misses confirmation (e.g. host paused until after timeout),
service/core/host_launch.rs:893-927 aborts the runtime and returns an error. service/core/host_tabs.rs:1622-34 marks
retry, excluding re-adoption at 1738. This is never a startup placeholder (hosts/terminal.rs:2322), so every retry at
host_tabs.rs:1491-1509,1710-12 goes back to end_runtime_host. hosts/terminal.rs:2614-32 only returns frozen liveness
once the channel closed, and adopted_process at 2713 is fixed. No future observation can prove disappearance. Earlier
end_launch_host had a fallback, too broad for a tab. Keep R-W9XEF and R-KW9AD by checking only for verified absence
after an unconfirmed shutdown, never sending Shutdown or signalling a replacement. Inspect
service/core/tests/host_terminals.rs:9915-9936 which protects a replacement but misses eventual absence. Synthesis
clarifies the difference from stale cleanup advice. host_tabs.rs:1634 promises continued attempts, but the channel
cannot refresh. hosts/terminal.rs:4820-4838 checks socket absence for a peerless shutdown only during the initial wait.
After abort use fresh record settlement to rule out a still-live process even with a missing socket. R-XJFA6 does not
expressly accept a permanently stale cleanup loop.

Suggested bucket: other, rare persistent failed cleanup. Confidence: likely, the loop is certain given the state,
transient failure to obtain a peer on an otherwise healthy connection is unverified in practice.

Possible coverage: R-KW9AD refuses an unknown process but does not explicitly accept endlessly failing after confirmed
disappearance. R-P4JPM requires retries.

Clarification: verified conditional production route by source, not observed in execution. Under
crates/farhelm-supervisor/src/, service/core/host_tabs.rs:846-851 accepts fresh adoption without requiring a peer. On
Linux, procs.rs:1086-1091,1153-1166,335-341 converts an error opening /proc/<host pid>/stat into no identity through
hosts/process.rs:73-80,110-113. A concrete resource condition is a connected Unix socket occupying the last available
descriptor. The stat file open can fail with EMFILE while the existing stream still exchanges Hello and Welcome.
hosts/client.rs:1410-1451,1262-1265,655-665 preserves None on success and performs the process search only on connection
failure. Another descriptor can become free while awaiting the greeting, before the separate child check.
hosts/terminal.rs:1926-1944,2103-2105 accepts the child's successful pin and stores the absent host identity. This is
production code independent of test-only unnamed handles. A later shutdown that finishes with ended=false publishes
ShutdownUnconfirmed at hosts/terminal.rs:4709-4726. That closed channel cannot later return Gone, the only successful
error branch at service/core/host_launch.rs:903-906. Retry can therefore stay stuck for the lifetime of this handle. The
specific combination of transient resource pressure and later shutdown failure, its frequency and user impact in
practice remain unobserved. No claim of permanent loss across supervisor restart. Retain other priority and likely
real-world impact assessment.
