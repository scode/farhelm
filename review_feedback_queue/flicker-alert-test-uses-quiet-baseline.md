# The end-to-end test that a brief wait sends no alert can no longer fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test that says it proves a brief wait sends no alert proves nothing about that. If the host refresh loop started
alerting on waits that ended within the settling time, this part of the test would still pass.

## Details

Bucket: `other`. A test gap with a unit test of the policy beside it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-notices-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/ntfy_tests.rs:1397`.

`manager_observations_settle_without_flicker_or_unknown_alerts` (`ntfy_tests.rs:1360`) saves waiting alerts on directly
through the store, then sets the session to Waiting and refreshes. The policy's first observation with alerts on is the
baseline (`Policy::observe` in `ntfy.rs`: `initialized` is false, so the spell is `Spell::Handled`), as R-VVY0N and
R-5NC2X say. The following Running reading, clock jump and refresh then assert that nothing was sent ('flickering spell
sent an alert', `ntfy_tests.rs:1397`), but a Handled spell can never send. The test's doc says 'flicker cancels it'. The
neighboring test `a_waiting_session_is_alerted_at_its_deadline_without_another_refresh` knows this and takes the
baseline first ('The first listing after alerts come on is the waiting baseline; take it while the session is not
waiting'). The later Unknown and final-alert phases are real: by then the policy is initialized. The unit test
`settle_flicker_and_reentry` covers flicker in the policy alone, so what is unchecked is the manager path.

Fix: add one `refresh_to_completion` after the save, before the first change(`SessionStatus::Waiting`).

Confidence: confirmed from source, not run.

Possible cover: none known.
