# More text below the visible part of a dialog

## What this was about

A long dialog can look complete even when more text is available by scrolling. For example, a bulk Delete can warn that
it removes whole environments while some of their names are out of view. How often this happens at ordinary window sizes
remains unmeasured.

## Things you should know

You chose to drop this report. I removed it from the queue and archived the decision. The behavior is unchanged.

## Open questions and possible follow-ups

None. The other two reports covered by the same decision have separate plans.

## PRs

- [#6870](https://github.com/scode/farhelm/pull/6870/changes) closes the report about dialog scrolling.

## Checks run, reused and skipped

I verified the single removal and checked that the other decisions stayed intact. The instruction and spec checks
passed. The Markdown formatter passed on the index, active ledger and new archive entry. Older entries have formatting
drift and are frozen. No test runs were reused. I skipped runtime tests because only records changed.

## Review gate

Opus High suggested labeling the change and bookmark. I added those labels and verified the draft link locally. Spec
review deferred to landing (#6855). No in-app text changed, so I skipped the wording review.
