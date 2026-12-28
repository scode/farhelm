# Hangup test cleanup can target a reused helper PID after the helper has exited

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

On a busy test machine, cleanup can stop an unrelated process if it has inherited a finished helper's process number.

## Details

Independent check. host_lifecycle.rs:1032–1069,1088–1129 and common/mod.rs:528–553 confirm both guards signal same-run
PIDs without rechecking. INTERNALS.md:389–397 explicitly permits this, but gives no rationale for accepting accidental
reuse affecting unrelated processes. R-AZJV7:451–464 explains only short, bounded windows. The cited exception therefore
lacks the required explicit justification for its full scope.

### Source from `terminal-tests/l11`

Change under review: bf0f19c038c8122a54b4173ca979a5c9e77b4815

Location: `crates/agent-host/tests/host_lifecycle.rs:1035-1036,1066-1069,1093,1124-1129`

The new job guard at host_lifecycle.rs:1036 remains armed after the test waits for the job to stop at 1068. The second
new guard at 1093 also outlives a helper free to exit after writing the marker at 1097,1125-1128. Follow scope exit into
crates/agent-host/tests/common/mod.rs:528-553. Drop reads the saved PID and sends SIGKILL to any PID above 1 without
verifying that the original process still owns it. The test has no wait handle keeping that number reserved. The
child-only guard predates the commit, which adds both helper cases. Disarm cleanup once each process is confirmed gone,
and use a process handle or verified process identity for failure cleanup. See the existing start_time helper at
common/mod.rs:496-517 and the reuse rationale at crates/agent-host/CONTRACT.md:381-384.

Suggested bucket: highest pending triage. Revised after checking the priority guidance. The trigger is test-only, but
the affected process can belong to someone else's work outside the test. PID reuse timing and the identity of any
subsequent process are uncertain. If classified as confined to maintainer tooling, this would instead be other.
Confidence: confirmed by source for unconditional cleanup, conditional on reuse for collateral effects. No execution
observed.

Possible cover: none

Proposed drop: none
