# The plan review page's test claims a check on misspelled fields that it never tries

Reviewed commit: b0f6112436cd59e7108ffe899fa2f1cc6779ddaf

## TLDR

Maintainer tooling: the page that asks the maintainer to approve landed plans marks some leftovers as needing a
decision. One check stops a misspelled marker from turning a decision into a mere note. The test says it covers that
check, but the check could be removed and the test would still pass.

## Details

Bucket: `other`. A gap in the tests of maintainer tooling; the code behind it is correct today.

From the trailing review of `ee83080ac531a020e31579c8274936a4ec8ba21a..b0f6112436cd59e7108ffe899fa2f1cc6779ddaf` (run
`e8b5f226-58d4-447b-8d4a-899122f1c799`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only.

### Unknown plan and leftover fields are refused but not tested

Reviewer record `settings-focus-terminal-tooling/f2` (finding, log line 14); location:
`scripts/plans-landing/test-landing.py:625`.

- Introduced by: `8e8f1214b1d285fc7cce0616be318bb351318a93` (#5926)
- Confidence: confirmed by source. The six `ReviewPage` tests were run and pass; that they would pass without the two
  checks is from reading, not from a run with the checks removed.
- Proposed drop: none
- Possible cover: none

The docstring of `test_review_page_validation_refuses_legacy_and_malformed_inputs` says `review_page` refuses "malformed
leftovers, unknown keys". Its only "unknown field" assertion passes an effort summary with a `todos` key. Nothing passes
an unknown plan field (`landing.py:920`) or an unknown leftover field (`landing.py:947`).

The leftover check matters more. `decision_needed` defaults to false when it is absent, so for
`{"text": "...", "decision-needed": true}` the unknown-field refusal is the only thing that keeps the item from being
shown as information only.

Fix: add one assertion for each of the two refusals.
