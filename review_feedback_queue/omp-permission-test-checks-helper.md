# A test the spec cites for OMP's permission modes checks only the test suite's own helper

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The spec says an end-to-end test guards how Farhelm passes the chosen permission mode to the OMP agent. That test never
runs Farhelm's launch code, so it would pass if Farhelm sent the wrong mode, and it expects the unrestricted mode as the
default while the product's default is the guarded one.

## Details

Bucket: `other`. A wrong coverage claim. The rule keeps real cover from the two compiler tests it also cites.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/structured_launches.rs:2908`.

R-Z7D9B (`CONTRACT/harness-omp.md:69`) names this test under `enforced_by` for `yolo` to `yolo`, `guarded` (preselected)
to `write` and `approve` to `always-ask`. The test (from line 2908) calls the file's private `assert_forwarded` with
literal command strings; no compiler, supervisor or process is involved. `assert_forwarded`'s OMP arm (from line 928)
treats an omitted permission as yolo and Guarded as 'no approval-mode option' (line 954); the product compiler gives an
omitted permission `--approval-mode write` (`crates/farhelm-helm/src/launches.rs:3425`,
`omp_vocabulary_is_closed_and_model_optional`). The comment in `invocation_with_script` says the fixture builds
supervisor inputs rather than helm requests, so this is a stale stand-in, not a product fault. No test in this file
launches OMP: `fake_harness_with_script` creates no `omp` executable (its table is at lines 423-431), so the OMP arms
are reached only by this self-test. The rule keeps real cover: the two compiler tests it also cites assert always-ask,
yolo and write.

Fix: drop the citation, or add an `omp` fake and launch a compiled selection per mode, and correct the helper's omitted
and Guarded arms.

Reviewer's suggested bucket: other; a coverage claim, no product defect.

Confidence: confirmed (source reading).

Possible cover: none known.
