# Two tests that a new update check clears the user's old answer pass without that clearing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm is meant to drop an old 'check failed' or 'update ready' answer to the user when the next automatic check
starts. If that broke, a stale answer could stay on screen or be treated as still current, and the tests written for it
would stay green.

## Details

Bucket: `other`. Test coverage only; the shipped code is correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-3/f8`. Source and contract analysis only, unless the text says otherwise.

Location: `crates/farhelm-desktop/src/updater.rs:3991`

The file is `crates/farhelm-desktop/src/updater.rs`, and the shipped code is correct today. `run_check` clears at its
start `shown_outcome` unless a failure is retained (955-957) and `user_update_ready` (958).

- `background_readiness_never_becomes_user_completion` (docstring at about 3988): 'a later automatic run also clears an
  earlier captured user outcome'. Before that run the test changes Installed from 1.1.0 to 1.0.0. `wake_once` passes the
  changed record to `record_installed` first, which itself clears `user_update_ready` (706-710), as
  `record_changes_invalidate_old_completion_without_starting_a_check` separately shows. The assertion after the wake
  therefore holds with line 958 removed. R-KQ5YV names this test.
- `an_old_outcome_clears_when_the_next_run_starts`: 'the outcome a user saw stays until the next run starts, and an
  automatic run clears it'. The automatic run in the test succeeds, and every successful outcome clears `shown_outcome`
  at the end of `run_check` (995-998). It passes with lines 955-957 removed. The case only those lines handle, a user's
  failed check followed by an automatic run that itself fails quietly (offline for less than three days), is not tested;
  the similar step in `success_clears_automatic_notices_and_manual_failures_take_precedence` has a retained automatic
  failure, where the answer is meant to stay.

No other test in the file was found to need either line: `check_now` clears `user_update_ready` itself (782), and the
remaining tests that follow a user's answer with an automatic run end in success.

Verify: trace the two tests with those lines removed (done by reading, not by running).

Fix: in the first, keep Installed at the waiting version, advance a day, wake, and assert the flag is clear. In the
second, sample the published activity from inside the probe, or make the automatic probe fail and assert Idle.

Confidence: confirmed from source.
