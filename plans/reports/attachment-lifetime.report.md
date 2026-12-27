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
