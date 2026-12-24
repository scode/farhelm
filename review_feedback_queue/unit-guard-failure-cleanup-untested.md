# The test for cleaning up after a failed real-machine run cleans up before it fails

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The test meant to prove that a failing real-machine provisioning test still removes the service and processes it started
does not test that. If the clean-up on failure broke, a failed test run could leave test supervisors and terminal
processes running on the developer's machine with nothing reporting it.

## Details

Bucket: `other`. Maintainer test harness only.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-6/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:15880`

`planted_failure` (`provisioning.rs:14547`) calls `guard.cleanup()`? first and only then returns the planted error. A
successful cleanup sets `cleaned = true`, so when the guard drops, `UnitGuard`'s Drop returns at once (14552-14554).
Everything the test checks afterwards (unit file gone, unit inactive and disabled, from 15915) is the result of the
explicit cleanup on the ordinary path, with no failure pending. The real failure path is a panic or failed assertion
between the guard's creation and the explicit cleanup in `real_provisioning_case`; it relies wholly on the Drop body,
which no assertion covers. Verify by reading: with the Drop impl emptied, this test still passes. The `UnitGuard` doc
comment says it 'remains safe on assertion failure as well as on the happy path', and the test's own doc says a planted
failure 'is followed by checked teardown', which reverses the actual order.

Fix: have `planted_failure` return its error without calling cleanup, so that Drop does the work, then keep the outer
checks; keep a separate check of `cleanup()` if wanted.

Confidence: confirmed from source.
