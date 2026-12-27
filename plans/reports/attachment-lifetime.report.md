## What this was about

A Delete question can say that no files will be deleted from a managed checkout. Someone who pasted a screenshot might
expect to keep it too. You chose to clarify the distinction in the spec and keep the current behavior.

## Things you should know

Delete removes the session's temporary copies of files, images, text uploaded as a file and audio. That can include the
only copy of a screenshot. A file dropped on the same computer also gets a separate copy. Editing the copy leaves the
original alone. The promise about checkout files applies only to the checkout.

Replace creates a new session before deleting the old one. If creation fails, the old session keeps its attachments.
Once deletion starts, a later failure can leave the old session without them. Farhelm reports the failure. Neither
Delete nor Replace needs a separate attachment warning or recovery offer.

Stop and Restart keep the attachments. An undelivered dictation recording still stays on the user's computer until
delivery or discard, even if the session is gone.

## Open questions and possible follow-ups

None. The decision covers the existing behavior and leaves the confirmation text unchanged.

## PRs

- [#6950](https://github.com/scode/farhelm/pull/6950/changes) resolves `delete-question-omits-attached-files.md`.

## Checks run, reused and skipped

These checks passed. The spec checker reported 382 warnings. The three in the edited contracts concern unchanged rules.
Verified that only the execution record changed when archiving the decision. No checks reused. Skipped runtime tests
because only specification prose and review records changed.

- `git diff --check 8c205646..HEAD`
- `dprint check CONTRACT/attachments.md CONTRACT/destructive-consent.md CONTRACT/sessions-lifecycle.md spec-lore/HISTORY.md`
- `python3 scripts/check-agents-md.py`
- `python3 -B scripts/spec-for check --warnings --diff 8c205646..HEAD`
- `python3 -B scripts/spec-for check`

## Review gate

Opus High caught wording that could obscure the existing consent exceptions, local copies and the separate recording
guarantee. I clarified all three. Spec review deferred to landing (#6855). Skipped user-facing text review because no
in-app or CLI wording changed.

### Landing

#### What else landed

Three plans landed together in this round, this one second. The others are `uninstall-retained-keys` and
`slow-host-remove-and-forget`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `invisible-chars-and-undo` (#6936), `ssh-signin-service-wait` (#6933),
  `hooks-quiet-after-uninstall` (#6929), `startup-duplicate-and-version-recovery` (#6939),
  `mac-moved-app-and-retry-schedule` (#6932 and #6938), `mac-release-test-evidence` (#6934, #6935 and #6941),
  `recipe-delete-keeps-snapshots` (#6940), `chat-restart-missing-folder-test` (#6942),
  `mac-dictation-activation-modifiers` (#6944) and `delete-empty-tensorlake-without-key` (#6943).

None of these changes when attachments are deleted.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
compared the new wording with what the code does on Stop, Restart, Delete and Replace. One more read the three plans of
the round against each other and against what main gained. They found nothing to fix in this plan and nothing that needs
a decision from you. The landing changed nothing in it after the review.

#### What changed in the report

- The checks in the report ran before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the landing's review:

- No test uploads a file, restarts the session and checks that the file is still there. The reviewer read the code and
  it does keep the file. A new test was outside this plan, which changes only the written rules. Nothing tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the three plans of this round together. The first reviewers read commit a57c95f5. The landing then
made its fixes, which gave f8cc238e, the final version. Those fixes change written rules and one line of a test script,
and nothing in Farhelm itself. So the results at a57c95f5 still count. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at a57c95f5; all 6904 passed, 19
  more are ignored by design (run 64cb133f-1043-444f-8643-7b39e999cb8e).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed there too.
- The first of the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke`, at f8cc238e. Of
  49 tests, 48 passed, and the one that pastes is always skipped on Linux (run 814c84ae-f47d-4b24-b445-c11ca46f1748).
- The second, `scripts/test-worker/test-worker.sh gui lifecycle`, at a57c95f5; every step passed (run
  0f166971-6c86-4445-b7c4-57497f1291f9).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at a57c95f5; all 8155
  passed, 182 more are ignored by design (run 44fffd10-0487-49ed-871e-72f91c185f85). One of them,
  `the_protocol_survives_a_login_zsh`, passes without checking anything where zsh is not installed, as here.
- The reference pictures of the app, `scripts/boat/boat-tests.ts goldens`, at a57c95f5; all match, so none had to change
  (run 074f6709-f17b-49ce-891d-d4e587c17c29).

On the development machine these passed at f8cc238e: `python3 -B scripts/spec-for check` at each of the round's three
commits (0 errors and 384 warnings at the last), `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 -B scripts/test-gui-agent.py`, `python3 -B scripts/test-gui-e2e-smoke.py`,
`python -B scripts/check-test-sleeps.py` with the isolated interpreter, and `dprint check` (Markdown formatting) on the
changed files, except the triage archive, which main already had unformatted. `python3 -B scripts/check-gui-lints.py`
and `python3 scripts/check-crate-layering.py` passed at a57c95f5.

An earlier run that failed, and why:

- The first of the two suites that drive the real app, at a57c95f5, before the landing's fix (run
  ebd422a5-f94f-469c-b2dc-1e0955afa3ac). Its uninstall test waited for the old wording of the notice, as the notes of
  `uninstall-retained-keys` explain.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
