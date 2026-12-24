# Create-retry tests for the first prompt and extra instructions never reach the interrupted-session path

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a later change dropped the user's first message or the blocked-alert instructions when Farhelm retries an interrupted
create, the tests written to catch that would still pass. No current misbehavior was found.

## Details

Bucket: `other`. Test gap only; the production code reads correctly today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-5/f2`. Source and contract analysis only, unless the text says
otherwise.

a_retry_takes_its_own_extra_instructions_and_is_not_refused_for_them
(`crates/farhelm-supervisor/src/service/core.rs:18651`) and
initial_prompt_retry_keeps_request_identity_and_refuses_changed_pending_text (core.rs:18695) build a Reservation value
by hand for session 'interrupted' and insert no session row; the second even asserts the row is absent. validate_retry
(core.rs:10503) therefore takes its `let Some(row) = row else` branch and returns validate_create(inputs), the ordinary
first-create validation. The code that recovers an interrupted attempt is the later LaunchRequest built from the stored
row, with `prompt: inputs.prompt` and `extra_instructions: inputs.extra_instructions`. The accepted-retry assertions
(recovered.prompt, recovered.extra_instructions) never reach it. Premise confirmed: insert_session_with_plan (store.rs,
from 3885) commits the reservation and the session row in one transaction, so a keyed create does not leave a pending
reservation without its row; the tests exercise a state production does not create. The changed-prompt refusal is
checked before the branch, so that half of the second test is sound. Rules relying on them: R-6K6BY's only enforced_by
is the first test, R-NCDCD's only named test is the second, and R-452P4 has only 'review'. Other coverage:
named_create_retry_retains_transient_argv_and_fingerprint (core.rs, from 18868) stores a row but passes prompt None and
extra_instructions None; a_retired_agent_retry_with_prompt_drift... (core.rs:30341) stores a row but tests a refusal. A
search of the supervisor service sources and crates/farhelm/tests/e2e for prompt or extra_instructions set to Some found
no accepted retry with a stored row.

Verify: replace either field in the row-backed LaunchRequest with None and confirm these tests still pass (not run).

Fix: insert a Launching row with its IntentClaim, as named_create_retry does, for both tests, and keep a separate case
for the missing-row fallback if it is still wanted.

Confidence: confirmed from source.
