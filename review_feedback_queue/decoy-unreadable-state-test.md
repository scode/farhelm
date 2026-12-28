# The new dual-marker decoy assertion treats an unreadable process state as proof of cleanup

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The test can pass without proving Stop ended the doubly labelled process if the test runner cannot read its state.

## Details

### Source from `agent-setup/f2`

Change under review: bb93d8d1566bb5c8b58bbf42c64dbafddbd934ea

Location: `crates/farhelm/tests/e2e/marker_model.rs:94`

crates/farhelm/tests/e2e/marker_model.rs:82-94 checks the environment, then relies solely on wait_until_pid_gone for
this decoy. Under crates/farhelm/tests/e2e/harness.rs:2590-2596,2545-2559 any read failure other than absence (for
example a temporarily exhausted file descriptor limit) or parse failure maps to None and immediately counts as gone. The
earlier check at 3055-3059 reads a different file before Stop. The test owns the child (harness.rs:3029-3046), so it
could poll Child::try_wait and propagate errors. The shared helper predates this change, but the new assertion
introduces this dependency for the sole witness of the selection rule. This is separate from the Codex test, which uses
an external process lookup.

Suggested bucket: other, test evidence only. Confidence: confirmed from source, no observed read failure.

Possible cover: none

Proposed drop: none
