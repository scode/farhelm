# Cancelling a local scripted proof leaves the detached agent host running across reruns

Reviewed commit: 60c3de926ed039aafc4dd00450d90b4c42740ff1

## TLDR

Each interrupted local proof can leave another background host and waiting helper until a different test suite cleans
them up.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review host-proof/l5 at `crates/farhelm/tests/claude_host_proof.rs:62`.

scripts/claude-host-proof/run.py:50-63,91-97 forwards cancellation to the recorder. scripts/record-test-run.py:1293-1307
signals the test group, but crates/agent-host/src/spawn.rs:156,461 gives host and helper separate sessions. Signal
termination skips Fixture and TestDir drops (crates/farhelm/tests/claude_host_proof.rs:45-55,
crates/farhelm-teststate/src/lib.rs:636-649). The host has no idle timeout (crates/agent-host/CONTRACT.md:369-375). The
recorder releases only its own directory (scripts/record-test-run.py:1593-1617), whereas both local and SSH test
directories use tempdir_in directly (claude_host_proof.rs:62,452), omitting the sweep at
crates/farhelm-teststate/src/lib.rs:662-686. Trace a cancellation while waiting for the denial. Give the surviving
runner ownership of run-specific host cleanup and wait for shutdown after the recorder exits. Keep the existing sweep as
fallback.

Reviewer priority — other, maintainer process cleanup only. Confidence: confirmed by source.

Possible overlap — scripts/claude-host-proof/README.md:49-52 documents the limitation. R-B7SE2 describes drop and sweep,
without accepting indefinite survival on cancellation. R-CH45P addresses files.
